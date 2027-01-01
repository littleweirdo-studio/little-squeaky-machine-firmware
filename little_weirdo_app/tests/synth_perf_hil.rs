#![no_std]
#![no_main]

extern crate alloc;
use app_common::soundbank_layout;

esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(test)]
#[embedded_test::tests]
mod tests {
    use alloc::{format, sync::Arc, vec, vec::Vec};
    use core::{fmt, hint::black_box};

    use crate::soundbank_layout::{self, SoundBank};
    use esp_alloc::heap_allocator;
    use esp_hal::{clock::CpuClock, ram, rtc_cntl::Rtc, timer::timg::TimerGroup};
    use esp_storage::FlashStorage;
    use little_weirdo::{
        effects::{
            Effect,
            bitcrunch::{Bitcrunch, BitcrunchConfiguration},
            delay::{Delay, DelayConfiguration},
            filter::{Filter, FilterConfig, FilterSlope, KindOfFilter},
            flanger::{Flanger, FlangerConfiguration},
            overdrive::{KindOfOverdrive, Overdrive, OverdriveConfiguration},
        },
        synth::{
            Clockable, Synth,
            data::{
                patches::{BoxedPatch, BoxedPatches},
                waveforms::{BoxedWaveform, BoxedWaveforms},
            },
            envelope::EnvelopeGenerator,
            mixer::Mixer,
            noise::{NoiseGenerator, NoiseKind},
            patch::{Patch, SoundSource},
            sample_voice::{BoxedSample, BoxedSamples, SampleVoice},
            waveform_oscillator::WaveformOscillator,
        },
    };
    use little_weirdo_filesystem::WeirdoFileSystem;
    use semihosting::io::Write;

    const SAMPLE_RATE: u32 = 44_100;
    const BLOCK_FRAMES: usize = 1_100;
    const MEASURED_BLOCKS: usize = 64;
    const WARMUP_FRAMES: usize = SAMPLE_RATE as usize;
    const SOUNDBANK_OFFSET: u32 = soundbank_layout::SOUNDBANK_OFFSET;
    const SOUNDBANK_SIZE: u32 = soundbank_layout::SOUNDBANK_SIZE;
    const WAVEFORM_BYTES: usize = 1_200;
    const BASE_COMPONENT_WORKLOADS: usize = 19;

    #[derive(Clone, Copy)]
    struct BenchmarkResult {
        total_us: u64,
        min_us: u64,
        max_us: u64,
        deadline_misses: u32,
        nonzero_frames: usize,
    }

    fn report(args: fmt::Arguments<'_>) {
        let line = format!("{args}\n");
        let mut stdout = semihosting::io::stdout().expect("failed to open semihosting stdout");
        stdout
            .write_all(line.as_bytes())
            .expect("failed to write semihosting output");
    }

    macro_rules! report {
        ($($args:tt)*) => {
            report(format_args!($($args)*))
        };
    }

    macro_rules! fail {
        ($($args:tt)*) => {{
            report!($($args)*);
            panic!("synth performance test failed");
        }};
    }

    fn read_soundbank_value(
        filesystem: &mut WeirdoFileSystem<FlashStorage<'_>>,
        key: u32,
    ) -> Vec<u8> {
        let size = filesystem
            .size_of_key_value(key)
            .unwrap_or_else(|error| fail!("Failed to get soundbank key {key} size: {error:?}"))
            as usize;
        if size == 0 || size > SOUNDBANK_SIZE as usize {
            fail!("Soundbank key {key} has invalid size {size}");
        }
        let mut buffer = vec![0; size];
        let length = filesystem
            .read_key_value(key, &mut buffer)
            .unwrap_or_else(|error| fail!("Failed to read soundbank key {key}: {error:?}"))
            as usize;
        if length != size {
            fail!("Soundbank key {key} returned {length} bytes instead of {size}");
        }
        buffer
    }

    fn block_misses_deadline(elapsed_us: u64) -> bool {
        elapsed_us * u64::from(SAMPLE_RATE) > BLOCK_FRAMES as u64 * 1_000_000
    }

    fn benchmark(
        rtc: &Rtc<'_>,
        warmup_frames: usize,
        mut operation: impl FnMut(usize) -> i16,
    ) -> BenchmarkResult {
        for frame in 0..warmup_frames {
            black_box(operation(frame));
        }

        let mut result = BenchmarkResult {
            total_us: 0,
            min_us: u64::MAX,
            max_us: 0,
            deadline_misses: 0,
            nonzero_frames: 0,
        };
        for block in 0..MEASURED_BLOCKS {
            let start = rtc.current_time_us();
            for frame in 0..BLOCK_FRAMES {
                let output = black_box(operation(warmup_frames + block * BLOCK_FRAMES + frame));
                result.nonzero_frames += usize::from(output != 0);
            }
            let elapsed = rtc.current_time_us() - start;
            result.total_us += elapsed;
            result.min_us = result.min_us.min(elapsed);
            result.max_us = result.max_us.max(elapsed);
            result.deadline_misses += u32::from(block_misses_deadline(elapsed));
        }
        result
    }

    fn report_result(name: &str, result: &BenchmarkResult) {
        let frames = (MEASURED_BLOCKS * BLOCK_FRAMES) as u64;
        let mean_ns = result.total_us * 1_000 / frames;
        let budget = result.total_us * u64::from(SAMPLE_RATE) * 10_000 / (frames * 1_000_000);
        report!(
            "{name}: {mean_ns} ns/frame | block {}-{} us | avg budget {}.{:02}% | misses {}/{} | nonzero {}/{}",
            result.min_us,
            result.max_us,
            budget / 100,
            budget % 100,
            result.deadline_misses,
            MEASURED_BLOCKS,
            result.nonzero_frames,
            frames
        );
    }

    fn benchmark_component(
        rtc: &Rtc<'_>,
        completed: &mut usize,
        name: &str,
        operation: impl FnMut(usize) -> i16,
    ) {
        let result = benchmark(rtc, WARMUP_FRAMES, operation);
        *completed += 1;
        report_result(name, &result);
    }

    fn benchmark_components(
        rtc: &Rtc<'_>,
        patch: &Patch,
        patches: &Arc<BoxedPatches>,
        waveforms: &Arc<BoxedWaveforms>,
        samples: &Arc<BoxedSamples>,
    ) {
        let mut completed = 0;
        let mut expected = BASE_COMPONENT_WORKLOADS;
        let input: [i16; 64] = core::array::from_fn(|i| (i as i32 * 900 - 28_000) as i16);

        let mut oscillator_config = patch.voices[0];
        oscillator_config.soundbank_index = 0;
        oscillator_config.grains = false;
        oscillator_config.glide = false;
        oscillator_config.noise = NoiseKind::None;
        let mut oscillator =
            WaveformOscillator::new(oscillator_config, SAMPLE_RATE as u16, Arc::clone(waveforms));
        benchmark_component(rtc, &mut completed, "component oscillator waveform", |_| {
            oscillator.clock(None)
        });

        for patch in &patches.data {
            let patch = &patch.data;
            let SoundSource::Samples(config) = patch.source else {
                continue;
            };
            if !patch.name.starts_with("sf_") {
                continue;
            }
            let mut voice = SampleVoice::new(config, Arc::clone(samples)).unwrap_or_else(|error| {
                fail!(
                    "Failed to initialize wavetable oscillator {}: {error:?}",
                    patch.name
                )
            });
            assert!(voice.set_note(60));
            voice.open_gate();
            benchmark_component(
                rtc,
                &mut completed,
                "component oscillator wavetable / SoundFont",
                |_| voice.clock(None),
            );
            expected += 1;
            break;
        }

        let mut lfo_config = patch.lfos[0];
        lfo_config.soundbank_index = 0;
        lfo_config.time = 25;
        let mut lfo =
            WaveformOscillator::new_lfo(lfo_config, SAMPLE_RATE as u16, Arc::clone(waveforms));
        benchmark_component(rtc, &mut completed, "component LFO", |_| lfo.clock(None));

        let mut envelope_config = patch.envelops[0];
        envelope_config.attack_time = 5_000;
        for (name, curve) in [
            (
                "component envelope linear attack",
                little_weirdo::synth::envelope::EnvelopeCurve::Linear,
            ),
            (
                "component envelope logarithmic attack",
                little_weirdo::synth::envelope::EnvelopeCurve::Logarithmic,
            ),
        ] {
            let mut envelope = EnvelopeGenerator::new(envelope_config, SAMPLE_RATE as u16);
            envelope.set_curve(curve);
            envelope.open_gate();
            benchmark_component(rtc, &mut completed, name, |_| envelope.clock(None));
        }

        let mut noise = NoiseGenerator::new(NoiseKind::White, 1);
        benchmark_component(rtc, &mut completed, "component white noise", |_| {
            noise.sample()
        });

        let mixer = Mixer::new(patch.mixer_config);
        benchmark_component(rtc, &mut completed, "component mixer voice gain", |frame| {
            mixer.apply_voice_gain(black_box(input[frame % input.len()]), 50)
        });

        let mut filter_config = FilterConfig {
            enabled: true,
            cutoff_frequency: 20_000,
            resonance: 25_000,
            kind_of_filter: KindOfFilter::Low,
            slope: FilterSlope::Db12,
        };
        for (name, slope) in [
            ("component filter 12 dB", FilterSlope::Db12),
            ("component filter 24 dB", FilterSlope::Db24),
        ] {
            filter_config.slope = slope;
            let mut filter = Filter::new(filter_config);
            benchmark_component(rtc, &mut completed, name, |frame| {
                filter.clock(black_box(input[frame % input.len()]))
            });
        }

        filter_config.slope = FilterSlope::Db12;
        for (name, cache_entries) in [
            ("component filter modulation / no cache", 0),
            ("component filter modulation / 512-entry cache", 512),
        ] {
            let mut filter = Filter::new(filter_config);
            filter
                .set_coefficient_cache_capacity(cache_entries)
                .unwrap_or_else(|error| {
                    fail!("Failed to allocate filter benchmark cache: {error:?}")
                });
            benchmark_component(rtc, &mut completed, name, |frame| {
                filter_config.cutoff_frequency = 1_000 + (frame % 101) as u16 * 100;
                filter.reload(filter_config);
                filter.clock(black_box(input[frame % input.len()]))
            });
        }

        filter_config.cutoff_frequency = 20_000;
        filter_config.resonance = little_weirdo::effects::filter::shelf_gain_control(12);
        for (name, kind, slope) in [
            (
                "component low shelf 12 dB",
                KindOfFilter::LowShelf,
                FilterSlope::Db12,
            ),
            (
                "component low shelf 24 dB",
                KindOfFilter::LowShelf,
                FilterSlope::Db24,
            ),
            (
                "component high shelf 12 dB",
                KindOfFilter::HighShelf,
                FilterSlope::Db12,
            ),
            (
                "component high shelf 24 dB",
                KindOfFilter::HighShelf,
                FilterSlope::Db24,
            ),
        ] {
            filter_config.kind_of_filter = kind;
            filter_config.slope = slope;
            let mut filter = Filter::new(filter_config);
            benchmark_component(rtc, &mut completed, name, |frame| {
                filter.clock(black_box(input[frame % input.len()]))
            });
        }

        let mut shelf = Filter::new(filter_config);
        benchmark_component(rtc, &mut completed, "component shelf modulation", |frame| {
            filter_config.cutoff_frequency = 1_000 + (frame % 101) as u16 * 100;
            shelf.reload(filter_config);
            shelf.clock(black_box(input[frame % input.len()]))
        });

        let mut overdrive = Overdrive::new(OverdriveConfiguration {
            enabled: true,
            threshold: 4_096,
            kind: KindOfOverdrive::Soft,
            gain_percentage: 25,
        });
        benchmark_component(rtc, &mut completed, "component overdrive", |frame| {
            overdrive.clock(black_box(input[frame % input.len()]))
        });

        let mut bitcrunch = Bitcrunch::new(BitcrunchConfiguration {
            enabled: true,
            quantize_step: 256,
            sample_hold_interval: 4,
        });
        benchmark_component(rtc, &mut completed, "component bitcrunch", |frame| {
            bitcrunch.clock(black_box(input[frame % input.len()]))
        });

        let mut delay = Delay::new(
            DelayConfiguration {
                enabled: true,
                delay_time: 50,
                delay_decrease_percentage: 0,
                mix_percentage: 40,
                feedback: true,
                feedback_percentage: 30,
            },
            SAMPLE_RATE as u16,
        );
        benchmark_component(rtc, &mut completed, "component delay", |frame| {
            delay.clock(black_box(input[frame % input.len()]))
        });

        let mut flanger = Flanger::new(
            FlangerConfiguration {
                enabled: true,
                base_delay_time_ms: 2,
                depth_ms: 1,
                rate_hz: 1,
                mix_percentage: 40,
            },
            SAMPLE_RATE as u16,
        );
        benchmark_component(rtc, &mut completed, "component flanger", |frame| {
            flanger.clock(black_box(input[frame % input.len()]))
        });

        if completed != expected {
            fail!("Expected {expected} components, measured {completed}");
        }
    }

    fn benchmark_synth_filters(
        rtc: &Rtc<'_>,
        patches: &Arc<BoxedPatches>,
        waveforms: &Arc<BoxedWaveforms>,
    ) {
        let patch = &patches.data[0].data;
        // The external filter runs in the codec, so the synth only pays for its configuration.
        for (name, internal, external) in [
            ("synth filters: none", false, false),
            ("synth filters: internal", true, false),
            ("synth filters: external", false, true),
            ("synth filters: internal + external", true, true),
        ] {
            let mut synth = Synth::new(
                SAMPLE_RATE as u16,
                0,
                Arc::clone(patches),
                Arc::clone(waveforms),
            );
            synth
                .set_filter_cache_capacity(512)
                .unwrap_or_else(|error| fail!("Failed to allocate synth filter cache: {error:?}"));
            for (external_filter, wanted) in [(false, internal), (true, external)] {
                let mut control = synth.control();
                control.set_external_filter(external_filter);
                if control.filter_config(external_filter).enabled != wanted {
                    control.toggle_filter();
                }
            }
            for note in 0..patch.synth_config.mode.max_active_notes() {
                synth.note_on(60 + note as u8, 100);
            }
            let result = benchmark(rtc, WARMUP_FRAMES, |_| {
                let [left, right] = synth.clock_and_output();
                black_box(left) | black_box(right)
            });
            report_result(name, &result);
        }
    }

    #[test]
    #[timeout(7200)]
    fn all_synth_patches_meet_block_deadlines() {
        let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
        let rtc = Rtc::new(peripherals.RTC_TIMER);
        heap_allocator!(#[ram(reclaimed)] size: 64000);
        esp_alloc::psram_allocator!(peripherals.PSRAM, esp_hal::psram);
        let timg0 = TimerGroup::new(peripherals.TIMG0);
        esp_rtos::start(timg0.timer0);

        report!("ESP32-S3 Little Weirdo performance test");
        report!(
            "{SAMPLE_RATE} Hz | {BLOCK_FRAMES} frames/block | {MEASURED_BLOCKS} blocks | {WARMUP_FRAMES} warmup frames (except onset)"
        );
        report!(
            "Block deadline: 24943.31 us; standalone synth, no I2S, DMA or other firmware tasks"
        );
        report!("Loading soundbank from 0x{SOUNDBANK_OFFSET:08x}");
        let storage = FlashStorage::new(peripherals.FLASH);
        let mut filesystem = WeirdoFileSystem::new(storage, SOUNDBANK_OFFSET, SOUNDBANK_SIZE)
            .unwrap_or_else(|error| fail!("Failed to initialize soundbank filesystem: {error:?}"));
        let bytes = read_soundbank_value(&mut filesystem, soundbank_layout::SOUNDBANK_SETTINGS_KEY);
        let soundbank: SoundBank = postcard::from_bytes(&bytes)
            .unwrap_or_else(|error| fail!("Failed to decode soundbank metadata: {error:?}"));
        if !soundbank.is_valid()
            || soundbank.amount_of_patches == 0
            || soundbank.amount_of_waveforms == 0
        {
            fail!(
                "Soundbank must be valid and contain patches and waveforms; found {} and {}",
                soundbank.amount_of_patches,
                soundbank.amount_of_waveforms
            );
        }
        report!(
            "Soundbank '{}': {} patches, {} waveforms, {} samples, {} sampler patches",
            soundbank.name,
            soundbank.amount_of_patches,
            soundbank.amount_of_waveforms,
            soundbank.amount_of_samples,
            soundbank.amound_of_sampler_patches
        );

        let mut waveforms = BoxedWaveforms::new();
        for (bank, count) in soundbank.waveform_counts.iter().copied().enumerate() {
            for slot in 0..count {
                let index = bank as u16 * 100 + u16::from(slot);
                let bytes = read_soundbank_value(&mut filesystem, 200 + u32::from(index));
                if bytes.len() < WAVEFORM_BYTES {
                    fail!("Waveform {index} is too short: {} bytes", bytes.len());
                }
                assert!(waveforms.insert(index, BoxedWaveform::new(&bytes[..WAVEFORM_BYTES])));
            }
        }
        let waveforms = Arc::new(waveforms);
        let mut samples = BoxedSamples::new();
        for (bank, count) in soundbank.sample_counts.iter().copied().enumerate() {
            for slot in 0..count {
                let index = bank as u8 * 100 + slot;
                assert!(samples.insert(
                    index,
                    BoxedSample::new(read_soundbank_value(
                        &mut filesystem,
                        700 + u32::from(index)
                    ))
                ));
            }
        }
        let samples = Arc::new(samples);
        let mut patches = BoxedPatches::new();
        for index in 0..u32::from(soundbank.amount_of_patches) {
            let bytes = read_soundbank_value(&mut filesystem, index);
            let patch = Patch::from_postcard(&bytes)
                .unwrap_or_else(|error| fail!("Failed to decode patch {index}: {error:?}"));
            patches.add(BoxedPatch::new(patch));
        }
        let patches = Arc::new(patches);

        let mut total_misses = 0u32;
        let mut silent_phases = 0u32;
        let mut worst: Option<(u64, u16, &str)> = None;
        for index in 0..soundbank.amount_of_patches {
            let patch = &patches.data[usize::from(index)].data;
            let patch_index = u8::try_from(index).expect("validated patch index must fit in u8");
            let (internal_filter, external_filter) = patch.filter_configs();
            report!(
                "Patch {index}/{} '{}': mode {:?}, FM {}, internal filter {}, external filter {}, delay {}, flanger {}, overdrive {}, bitcrunch {}",
                soundbank.amount_of_patches,
                patch.name,
                patch.synth_config.mode,
                patch.fm_config.enabled,
                internal_filter.enabled,
                external_filter.enabled,
                patch.delay_config.enabled,
                patch.flanger_config.enabled,
                patch.overdrive_config.enabled,
                patch.bitcrunch_config.enabled
            );
            let mut synth = Synth::with_samples(
                SAMPLE_RATE as u16,
                patch_index,
                Arc::clone(&patches),
                Arc::clone(&waveforms),
                Arc::clone(&samples),
            )
            .unwrap_or_else(|error| fail!("Failed to initialize patch {index}: {error:?}"));
            synth
                .set_filter_cache_capacity(512)
                .unwrap_or_else(|error| {
                    fail!("Failed to allocate synth filter cache for patch {index}: {error:?}")
                });
            let mut reload_us = 0;
            for _ in 0..10 {
                let start = rtc.current_time_us();
                synth
                    .load_patch(patch_index)
                    .unwrap_or_else(|error| fail!("Failed to reload patch {index}: {error:?}"));
                reload_us += rtc.current_time_us() - start;
            }
            let note_count = if patch.fm_config.enabled {
                patch.synth_config.mode.max_active_notes().min(4)
            } else {
                patch.synth_config.mode.max_active_notes()
            };
            let base_note = match patch.source {
                little_weirdo::synth::patch::SoundSource::Samples(config) if config.is_drums => 36,
                _ => 60,
            };
            for note in 0..note_count {
                synth.note_on(base_note + note as u8, 100);
            }
            report!(
                "  {note_count} held notes | patch reload avg {} us",
                reload_us / 10
            );
            for (phase, warmup) in [("note onset", 0), ("after warmup", WARMUP_FRAMES)] {
                let result = benchmark(&rtc, warmup, |_| {
                    let [left, right] = synth.clock_and_output();
                    black_box(left) | black_box(right)
                });
                report_result(phase, &result);
                total_misses += result.deadline_misses;
                silent_phases += u32::from(result.nonzero_frames == 0);
                if worst.is_none_or(|(max, _, _)| result.max_us > max) {
                    worst = Some((result.max_us, index, phase));
                }
            }
        }

        report!("Component workloads:");
        benchmark_components(&rtc, &patches.data[0].data, &patches, &waveforms, &samples);
        report!(
            "Synth filter workloads (patch 0 '{}'):",
            patches.data[0].data.name
        );
        benchmark_synth_filters(&rtc, &patches, &waveforms);
        let (worst_us, worst_index, worst_phase) =
            worst.expect("validated soundbank contains patches");
        let deadline_units = BLOCK_FRAMES as i64 * 1_000_000;
        let remaining_units = deadline_units - worst_us as i64 * i64::from(SAMPLE_RATE);
        let headroom = if remaining_units >= 0 {
            remaining_units * 10_000 / deadline_units
        } else {
            -((-remaining_units * 10_000 + deadline_units - 1) / deadline_units)
        };
        let magnitude = headroom.unsigned_abs();
        let sign = if headroom < 0 { "-" } else { "" };
        report!(
            "Worst: patch {worst_index} '{}' / {worst_phase}, {worst_us} us; headroom {sign}{}.{:02}%",
            patches.data[usize::from(worst_index)].data.name,
            magnitude / 100,
            magnitude % 100
        );
        report!(
            "Whole synth: {total_misses}/{} deadline misses; {silent_phases}/{} silent phases",
            u32::from(soundbank.amount_of_patches) * 2 * MEASURED_BLOCKS as u32,
            u32::from(soundbank.amount_of_patches) * 2
        );
        if total_misses != 0 {
            fail!("FAIL: whole-synth blocks missed the deadline");
        }
        report!("PASS: all measured whole-synth blocks met the deadline");
    }
}
