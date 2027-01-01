#![no_std]
#![no_main]

mod display_text;
mod return_button;
mod soundbank_flash;
use app_common::{boot_selection, encoder_navigation, progress_bar, soundbank_layout};

use alloc::{format, string::String, sync::Arc, vec, vec::Vec};
use core::hint::black_box;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use embedded_graphics::{
    Drawable,
    mono_font::MonoTextStyle,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point},
    text::{Baseline, Text},
};
use embedded_graphics_unicodefonts::MONO_6X10;
use esp_alloc::heap_allocator;
use esp_backtrace as _;
use esp_bootloader_esp_idf::partitions::{Error as BootError, FlashStorage as BootFlash};
use esp_hal::{
    flash::{Config as FlashConfig, Flash},
    gpio::{Input, InputConfig, Pull},
    ram,
    rtc_cntl::Rtc,
    system::software_reset,
};
use esp_println::println;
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
        patch::Patch,
        sample_voice::{BoxedSample, BoxedSamples},
        waveform_oscillator::WaveformOscillator,
    },
};
use little_weirdo_filesystem::WeirdoFileSystem;
use ssd1306::{
    I2CDisplayInterface, Ssd1306, mode::DisplayConfig, prelude::DisplayRotation,
    size::DisplaySize128x64,
};

use esp_hal::timer::timg::TimerGroup;

extern crate alloc;
use esp_alloc as _;

use soundbank_flash::SoundbankFlash;
use soundbank_layout::{SOUNDBANK_SIZE, SoundBank};

const SAMPLE_RATE: u32 = 44_100;
const BLOCK_FRAMES: usize = 1_100;
const MEASURED_BLOCKS: usize = 64;
const WARMUP_FRAMES: usize = SAMPLE_RATE as usize;
const WAVEFORM_BYTES: usize = 1200;
const COMPONENT_WORKLOADS: usize = 18;

#[derive(Clone, Copy)]
struct BenchmarkResult {
    total_us: u64,
    min_us: u64,
    max_us: u64,
    deadline_misses: u32,
    nonzero_frames: usize,
}

struct PatchResult {
    index: u16,
    notes: usize,
    reload_us: u64,
    onset: BenchmarkResult,
    warmed: BenchmarkResult,
}

struct ComponentResult {
    name: &'static str,
    result: BenchmarkResult,
}

type DisplayPage = [String; 6];

fn draw_page<D: DrawTarget<Color = BinaryColor>>(display: &mut D, page: &DisplayPage)
where
    D::Error: core::fmt::Debug,
{
    display.clear(BinaryColor::Off).expect("OLED clear failed");
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    for (row, line) in page.iter().enumerate() {
        Text::with_baseline(
            &display_text::fit_line(line),
            Point::new(0, row as i32 * 10),
            style,
            Baseline::Top,
        )
        .draw(display)
        .expect("OLED drawing failed");
    }
}

fn progress_page(completed: usize, total: usize, stage: &str) -> DisplayPage {
    let percentage = display_text::progress_percentage(completed, total);
    [
        "PERFORMANCE TEST".into(),
        "RUNNING".into(),
        stage.into(),
        format!(
            "{} {}%",
            progress_bar::percentage_bar(percentage),
            percentage
        ),
        format!("{completed}/{total} workloads"),
        "Hold M: launcher".into(),
    ]
}

fn result_page(title: String, name: String, result: &BenchmarkResult) -> DisplayPage {
    let frames = (MEASURED_BLOCKS * BLOCK_FRAMES) as u64;
    let mean_ns = result.total_us * 1_000 / frames;
    let budget = result.total_us * u64::from(SAMPLE_RATE) * 10_000 / (frames * 1_000_000);
    [
        title,
        name,
        format!("Avg {mean_ns}ns {}.{:02}%", budget / 100, budget % 100),
        format!("us {}-{}", result.min_us, result.max_us),
        format!("Miss {}/{}", result.deadline_misses, MEASURED_BLOCKS),
        format!("NZ {}/{}", result.nonzero_frames, frames),
    ]
}

fn print_table_header() {
    println!(
        "{:<46} {:>9} {:>13} {:>10} {:>9} {:>13}",
        "Workload", "ns/frame", "min/max us", "avg budget", "misses", "nonzero"
    );
    println!("{}", "-".repeat(106));
}

fn print_result(name: &str, result: &BenchmarkResult) {
    let frames = (MEASURED_BLOCKS * BLOCK_FRAMES) as u64;
    let mean_ns = result.total_us * 1_000 / frames;
    let budget_hundredths =
        result.total_us * u64::from(SAMPLE_RATE) * 10_000 / (frames * 1_000_000);
    println!(
        "{:<46} {:>9} {:>6}/{:<6} {:>6}.{:02}% {:>4}/{:<4} {:>6}/{:<6}",
        name,
        mean_ns,
        result.min_us,
        result.max_us,
        budget_hundredths / 100,
        budget_hundredths % 100,
        result.deadline_misses,
        MEASURED_BLOCKS,
        result.nonzero_frames,
        frames
    );
}

fn read_soundbank_value(
    filesystem: &mut WeirdoFileSystem<SoundbankFlash<'_>>,
    key: u32,
) -> Vec<u8> {
    let size = filesystem
        .size_of_key_value(key)
        .expect("failed to get soundbank value size") as usize;
    assert!(
        size > 0 && size <= SOUNDBANK_SIZE as usize,
        "soundbank key {key} has invalid size {size}"
    );
    let mut buffer = vec![0u8; size];
    let length = filesystem
        .read_key_value(key, &mut buffer)
        .expect("failed to read soundbank value") as usize;
    assert_eq!(length, size, "soundbank key {key} has inconsistent size");
    buffer
}

fn benchmark(
    rtc: &Rtc<'_>,
    results: &mut Vec<ComponentResult>,
    progress: &mut impl FnMut(Option<&str>),
    name: &'static str,
    mut operation: impl FnMut(usize) -> i16,
) {
    let result = benchmark_after_warmup(rtc, WARMUP_FRAMES, progress, &mut operation);
    print_result(name, &result);
    results.push(ComponentResult { name, result });
    progress(Some(name));
}

fn benchmark_after_warmup(
    rtc: &Rtc<'_>,
    warmup_frames: usize,
    progress: &mut impl FnMut(Option<&str>),
    mut operation: impl FnMut(usize) -> i16,
) -> BenchmarkResult {
    for start in (0..warmup_frames).step_by(BLOCK_FRAMES) {
        progress(None);
        for frame in start..(start + BLOCK_FRAMES).min(warmup_frames) {
            black_box(operation(frame));
        }
    }

    let mut total_us = 0u64;
    let mut min_us = u64::MAX;
    let mut max_us = 0u64;
    let mut deadline_misses = 0;
    let mut nonzero_frames = 0usize;
    for block in 0..MEASURED_BLOCKS {
        progress(None);
        let start = rtc.current_time_us();
        for frame in 0..BLOCK_FRAMES {
            let output = black_box(operation(warmup_frames + block * BLOCK_FRAMES + frame));
            nonzero_frames += usize::from(output != 0);
        }
        let elapsed = rtc.current_time_us() - start;
        total_us += elapsed;
        min_us = min_us.min(elapsed);
        max_us = max_us.max(elapsed);
        if elapsed * u64::from(SAMPLE_RATE) > BLOCK_FRAMES as u64 * 1_000_000 {
            deadline_misses += 1;
        }
    }
    BenchmarkResult {
        total_us,
        min_us,
        max_us,
        deadline_misses,
        nonzero_frames,
    }
}

fn benchmark_components(
    rtc: &Rtc<'_>,
    patch: &Patch,
    waveforms: &Arc<BoxedWaveforms>,
    progress: &mut impl FnMut(Option<&str>),
) -> Vec<ComponentResult> {
    let mut results = Vec::new();
    let input: [i16; 64] = core::array::from_fn(|i| (i as i32 * 900 - 28_000) as i16);

    let mut oscillator_config = patch.voices[0];
    oscillator_config.soundbank_index = 0;
    oscillator_config.grains = false;
    oscillator_config.glide = false;
    oscillator_config.noise = NoiseKind::None;
    let mut oscillator =
        WaveformOscillator::new(oscillator_config, SAMPLE_RATE as u16, Arc::clone(waveforms));
    benchmark(rtc, &mut results, progress, "component oscillator", |_| {
        oscillator.clock(None)
    });

    let mut lfo_config = patch.lfos[0];
    lfo_config.soundbank_index = 0;
    lfo_config.time = 25;
    let mut lfo =
        WaveformOscillator::new_lfo(lfo_config, SAMPLE_RATE as u16, Arc::clone(waveforms));
    benchmark(rtc, &mut results, progress, "component LFO", |_| {
        lfo.clock(None)
    });

    let mut envelope_config = patch.envelops[0];
    envelope_config.attack_time = 5_000;
    let mut envelope = EnvelopeGenerator::new(envelope_config, SAMPLE_RATE as u16);
    envelope.open_gate();
    benchmark(
        rtc,
        &mut results,
        progress,
        "component envelope attack",
        |_| envelope.clock(None),
    );

    let mut noise = NoiseGenerator::new(NoiseKind::White, 1);
    benchmark(rtc, &mut results, progress, "component white noise", |_| {
        noise.sample()
    });

    let mixer = Mixer::new(patch.mixer_config);
    benchmark(
        rtc,
        &mut results,
        progress,
        "component mixer voice gain",
        |frame| mixer.apply_voice_gain(black_box(input[frame % input.len()]), 50),
    );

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
        benchmark(rtc, &mut results, progress, name, |frame| {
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
            .expect("filter benchmark cache allocation failed");
        benchmark(rtc, &mut results, progress, name, |frame| {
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
        benchmark(rtc, &mut results, progress, name, |frame| {
            filter.clock(black_box(input[frame % input.len()]))
        });
    }

    let mut shelf = Filter::new(filter_config);
    benchmark(
        rtc,
        &mut results,
        progress,
        "component shelf modulation",
        |frame| {
            filter_config.cutoff_frequency = 1_000 + (frame % 101) as u16 * 100;
            shelf.reload(filter_config);
            shelf.clock(black_box(input[frame % input.len()]))
        },
    );

    let mut overdrive = Overdrive::new(OverdriveConfiguration {
        enabled: true,
        threshold: 4_096,
        kind: KindOfOverdrive::Soft,
        gain_percentage: 25,
    });
    benchmark(
        rtc,
        &mut results,
        progress,
        "component overdrive",
        |frame| overdrive.clock(black_box(input[frame % input.len()])),
    );

    let mut bitcrunch = Bitcrunch::new(BitcrunchConfiguration {
        enabled: true,
        quantize_step: 256,
        sample_hold_interval: 4,
    });
    benchmark(
        rtc,
        &mut results,
        progress,
        "component bitcrunch",
        |frame| bitcrunch.clock(black_box(input[frame % input.len()])),
    );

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
    benchmark(rtc, &mut results, progress, "component delay", |frame| {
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
    benchmark(rtc, &mut results, progress, "component flanger", |frame| {
        flanger.clock(black_box(input[frame % input.len()]))
    });
    results
}

fn return_to_launcher(
    button: &Input<'_>,
    state: &mut return_button::ReturnButton,
    flash: &mut BootFlash<'_>,
    rtc: &Rtc<'_>,
) -> Result<bool, BootError> {
    if !state.update(button.is_low(), rtc.current_time_us()) {
        return Ok(false);
    }
    boot_selection::select_launcher(flash)?;
    Ok(true)
}

esp_bootloader_esp_idf::esp_app_desc!();
app_common::app_metadata!("Performance", app_common::app_metadata::Icon::Rocket);

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    // init CPU
    let config = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::max());

    let peripherals = esp_hal::init(config);
    let rtc = Rtc::new(peripherals.RTC_TIMER);

    // Use 64kB in dram2_seg for the heap, which is otherwise unused.
    heap_allocator!(#[ram(reclaimed)] size: 64000);

    // Initialize PSRAM and add it as a heap memory region
    esp_alloc::psram_allocator!(peripherals.PSRAM, esp_hal::psram);

    let i2c_config =
        esp_hal::i2c::master::Config::default().with_frequency(esp_hal::time::Rate::from_khz(400));
    let i2c = esp_hal::i2c::master::I2c::new(peripherals.I2C0, i2c_config)
        .expect("failed to initialize OLED I2C")
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48);
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate180)
        .into_buffered_graphics_mode();
    let display_ready = match display.init() {
        Ok(()) => {
            println!("> OLED initialized");
            true
        }
        Err(error) => {
            println!(
                "> OLED initialization failed: {error:?}; results remain available over serial"
            );
            false
        }
    };
    if display_ready {
        draw_page(
            &mut display,
            &[
                "PERFORMANCE TEST".into(),
                "RUNNING".into(),
                "Loading soundbank".into(),
                format!("{} 0%", progress_bar::percentage_bar(0)),
                String::new(),
                "Hold M: launcher".into(),
            ],
        );
        if let Err(error) = display.flush() {
            println!("> OLED update failed: {error:?}");
        }
    }

    let input_config = InputConfig::default().with_pull(Pull::Up);
    let encoder_a = Input::new(peripherals.GPIO16, input_config);
    let encoder_b = Input::new(peripherals.GPIO8, input_config);
    let button = Input::new(peripherals.GPIO0, input_config);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    println!("> ESP32-S3 Little Weirdo performance run start");
    println!(
        "> 44.1 kHz; {BLOCK_FRAMES} frames/block; {MEASURED_BLOCKS} measured blocks; {WARMUP_FRAMES} warmup frames except note onset"
    );
    println!("> Block deadline: 24943.31 us. Times include measurement and loop overhead.");
    println!("> Standalone synth: no I2S, codec, DMA, or other firmware tasks.");
    println!(
        "> Heap free before soundbank: {} bytes",
        esp_alloc::HEAP.free()
    );

    let flash = match Flash::new(peripherals.FLASH, FlashConfig::default()) {
        Ok(flash) => flash,
        Err(error) => {
            println!("> Flash initialization failed: {error:?}");
            if display_ready {
                draw_page(
                    &mut display,
                    &[
                        "FLASH INIT FAILED".into(),
                        "Restart the device".into(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ],
                );
                if let Err(display_error) = display.flush() {
                    println!("> OLED update failed: {display_error:?}");
                }
            }
            return;
        }
    };
    let capacity = flash.capacity();
    let mut filesystem: WeirdoFileSystem<SoundbankFlash<'_>> = WeirdoFileSystem::new(
        SoundbankFlash { flash, capacity },
        soundbank_layout::SOUNDBANK_OFFSET,
        soundbank_layout::SOUNDBANK_SIZE,
    )
    .expect("failed to initialize soundbank filesystem");

    let mut button_state = return_button::ReturnButton::new();
    let mut update =
        |flash: &mut BootFlash<'_>, page: Option<&DisplayPage>| match return_to_launcher(
            &button,
            &mut button_state,
            flash,
            &rtc,
        ) {
            Ok(true) => {
                println!("> Returning to launcher; release M");
                if display_ready {
                    draw_page(
                        &mut display,
                        &[
                            "RETURN TO LAUNCHER".into(),
                            "Release M".into(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                        ],
                    );
                    if let Err(error) = display.flush() {
                        println!("> OLED update failed: {error:?}");
                    }
                }
                let mut released_at = None;
                loop {
                    if button.is_low() {
                        released_at = None;
                    } else {
                        let start = *released_at.get_or_insert_with(|| rtc.current_time_us());
                        if rtc.current_time_us().saturating_sub(start) >= 30_000 {
                            break;
                        }
                    }
                    core::hint::spin_loop();
                }
                software_reset();
            }
            Err(error) => {
                println!("> Return to launcher failed: {error:?}");
                if display_ready {
                    draw_page(
                        &mut display,
                        &[
                            "RETURN FAILED".into(),
                            "Release M and retry".into(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                        ],
                    );
                    if let Err(display_error) = display.flush() {
                        println!("> OLED update failed: {display_error:?}");
                    }
                }
            }
            Ok(false) if display_ready => {
                if let Some(page) = page {
                    draw_page(&mut display, page);
                    if let Err(error) = display.flush() {
                        println!("> OLED update failed: {error:?}");
                    }
                }
            }
            Ok(false) => {}
        };
    update(&mut filesystem.storage.flash, None);
    let buf = read_soundbank_value(&mut filesystem, soundbank_layout::SOUNDBANK_SETTINGS_KEY);
    let sound_bank: SoundBank = postcard::from_bytes(&buf).expect("invalid soundbank metadata");
    assert!(sound_bank.is_valid(), "invalid or unsupported soundbank");
    assert!(sound_bank.amount_of_patches > 0, "soundbank has no patches");
    assert!(
        sound_bank.amount_of_waveforms > 0,
        "soundbank must contain waveforms"
    );
    let patch_count = sound_bank.amount_of_patches;
    assert!(patch_count <= 256, "synth supports at most 256 patches");
    println!(
        "> Soundbank '{}' contains {} patches and {} waveforms; benchmarking all patches",
        sound_bank.name, patch_count, sound_bank.amount_of_waveforms
    );

    let mut wt_on_heap = BoxedWaveforms::new();
    for (bank, count) in sound_bank.waveform_counts.iter().copied().enumerate() {
        for slot in 0..count {
            update(&mut filesystem.storage.flash, None);
            let wt = bank as u16 * 100 + u16::from(slot);
            let waveform = read_soundbank_value(&mut filesystem, 200 + u32::from(wt));
            assert!(
                waveform.len() >= WAVEFORM_BYTES,
                "waveform {wt} is too short: {} bytes",
                waveform.len()
            );
            if waveform.len() > WAVEFORM_BYTES {
                println!(
                    "> Waveform {wt} has {} bytes; using first {WAVEFORM_BYTES} as in production",
                    waveform.len()
                );
            }
            assert!(wt_on_heap.insert(wt, BoxedWaveform::new(&waveform[..WAVEFORM_BYTES])));
        }
    }
    let wt = Arc::new(wt_on_heap);

    let mut samples = BoxedSamples::new();
    for (bank, count) in sound_bank.sample_counts.iter().copied().enumerate() {
        for slot in 0..count {
            update(&mut filesystem.storage.flash, None);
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

    let mut patches_on_heap = BoxedPatches::new();
    for pt in 0..u32::from(patch_count) {
        update(&mut filesystem.storage.flash, None);
        let patch_data = read_soundbank_value(&mut filesystem, pt);
        let patch = Patch::from_postcard(&patch_data).expect("failed to decode soundbank patch");
        patches_on_heap.add(BoxedPatch::new(patch));
    }

    let patches = Arc::new(patches_on_heap);

    let total_workloads = usize::from(patch_count) * 2 + COMPONENT_WORKLOADS;
    update(
        &mut filesystem.storage.flash,
        Some(&progress_page(0, total_workloads, "Starting")),
    );
    let mut completed_workloads = 0usize;
    let mut progress = |stage: Option<&str>| {
        let page = stage.map(|stage| {
            completed_workloads += 1;
            let stage = stage.strip_prefix("component ").unwrap_or(stage);
            progress_page(completed_workloads, total_workloads, stage)
        });
        update(&mut filesystem.storage.flash, page.as_ref());
    };

    println!("\n=== WHOLE SYNTH: ALL PATCHES ===");
    print_table_header();
    let mut worst_block_us = 0;
    let mut worst_patch_index = 0;
    let mut worst_phase = "";
    let mut total_misses = 0u32;
    let mut silent_phases = 0u32;
    let mut patch_results = Vec::with_capacity(usize::from(patch_count));
    for index in 0..patch_count {
        progress(None);
        let patch = &patches.data[usize::from(index)].data;
        let (internal_filter, external_filter) = patch.filter_configs();
        println!(
            "\nPatch {index}: '{}' | mode {:?} | FM {} | internal filter {} | external filter {} | delay {} | flanger {} | overdrive {} | bitcrunch {}",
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
            u8::try_from(index).expect("patch index exceeds synth limit"),
            Arc::clone(&patches),
            Arc::clone(&wt),
            Arc::clone(&samples),
        )
        .expect("failed to initialize synth patch");
        synth
            .set_filter_cache_capacity(512)
            .expect("failed to allocate synth filter cache");
        let mut patch_load_us = 0u64;
        for _ in 0..10 {
            progress(None);
            let start = rtc.current_time_us();
            synth
                .load_patch(u8::try_from(index).expect("patch index exceeds synth limit"))
                .expect("failed to reload synth patch");
            patch_load_us += rtc.current_time_us() - start;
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
        println!(
            "  {note_count} held notes | patch reload avg {} us",
            patch_load_us / 10
        );
        let onset = benchmark_after_warmup(&rtc, 0, &mut progress, |_| {
            let [left, right] = synth.clock_and_output();
            black_box(left) | black_box(right)
        });
        progress(Some(&format!("P{index} onset")));
        let warmed = benchmark_after_warmup(&rtc, WARMUP_FRAMES, &mut progress, |_| {
            let [left, right] = synth.clock_and_output();
            black_box(left) | black_box(right)
        });
        progress(Some(&format!("P{index} warm")));
        for (phase, result) in [("note onset", onset), ("after warmup", warmed)] {
            print_result(phase, &result);
            total_misses += result.deadline_misses;
            silent_phases += u32::from(result.nonzero_frames == 0);
            if (index == 0 && phase == "note onset") || result.max_us > worst_block_us {
                worst_block_us = result.max_us;
                worst_patch_index = index;
                worst_phase = phase;
            }
        }
        patch_results.push(PatchResult {
            index,
            notes: note_count,
            reload_us: patch_load_us / 10,
            onset,
            warmed,
        });
    }

    println!("\n=== COMPONENTS ===");
    print_table_header();
    let component_results = benchmark_components(&rtc, &patches.data[0].data, &wt, &mut progress);
    assert_eq!(
        component_results.len(),
        COMPONENT_WORKLOADS,
        "component progress count is out of date"
    );
    drop(progress);
    assert_eq!(completed_workloads, total_workloads);

    let deadline_units = BLOCK_FRAMES as i64 * 1_000_000;
    let remaining_units = deadline_units - worst_block_us as i64 * i64::from(SAMPLE_RATE);
    let headroom_hundredths = if remaining_units >= 0 {
        remaining_units * 10_000 / deadline_units
    } else {
        -((-remaining_units * 10_000 + deadline_units - 1) / deadline_units)
    };
    let magnitude = headroom_hundredths.unsigned_abs();
    let sign = if headroom_hundredths < 0 { "-" } else { "" };
    println!("\n=== OVERALL SYNTH HEADROOM ===");
    println!(
        "  {sign}{}.{:02}% | worst measured block {worst_block_us} us / 24943.31 us deadline",
        magnitude / 100,
        magnitude % 100
    );
    println!(
        "  Worst: patch {worst_patch_index} '{}' / {worst_phase}",
        patches.data[usize::from(worst_patch_index)].data.name
    );
    println!(
        "  Deadline misses: {total_misses}/{} blocks | Silent phases: {silent_phases}/{}",
        u32::from(patch_count) * 2 * MEASURED_BLOCKS as u32,
        u32::from(patch_count) * 2
    );
    println!("  Headroom covers whole-synth blocks only; negative means over deadline.");
    println!(
        "> Performance run complete; heap free: {} bytes",
        esp_alloc::HEAP.free()
    );

    let mut pages: Vec<DisplayPage> =
        Vec::with_capacity(1 + patch_results.len() * 3 + component_results.len());
    pages.push([
        "M:launcher enc1".into(),
        format!("Headroom {sign}{}.{:02}%", magnitude / 100, magnitude % 100),
        format!(
            "Worst P{worst_patch_index} {}",
            if worst_phase == "note onset" {
                "onset"
            } else {
                "warm"
            }
        ),
        format!("Max {worst_block_us}us"),
        format!(
            "Miss {total_misses}/{}",
            u32::from(patch_count) * 2 * MEASURED_BLOCKS as u32
        ),
        format!("Silent {silent_phases}/{}", u32::from(patch_count) * 2),
    ]);
    for result in &patch_results {
        update(&mut filesystem.storage.flash, None);
        let patch = &patches.data[usize::from(result.index)].data;
        let (internal_filter, external_filter) = patch.filter_configs();
        pages.push([
            format!("P{} info", result.index),
            patch.name.clone(),
            format!("{:?} notes {}", patch.synth_config.mode, result.notes),
            format!(
                "FM:{} F:{} X:{}",
                u8::from(patch.fm_config.enabled),
                u8::from(internal_filter.enabled),
                u8::from(external_filter.enabled)
            ),
            format!(
                "D{} F{} O{} B{}",
                u8::from(patch.delay_config.enabled),
                u8::from(patch.flanger_config.enabled),
                u8::from(patch.overdrive_config.enabled),
                u8::from(patch.bitcrunch_config.enabled)
            ),
            format!("Reload {}us", result.reload_us),
        ]);
        pages.push(result_page(
            format!("P{} onset", result.index),
            patch.name.clone(),
            &result.onset,
        ));
        pages.push(result_page(
            format!("P{} warm", result.index),
            patch.name.clone(),
            &result.warmed,
        ));
    }
    for component in &component_results {
        update(&mut filesystem.storage.flash, None);
        let name = match component.name {
            "component filter modulation / no cache" => "filter mod no cache",
            "component filter modulation / 512-entry cache" => "filter mod cached",
            name => name.strip_prefix("component ").unwrap_or(name),
        };
        pages.push(result_page("Part".into(), name.into(), &component.result));
    }
    let page_count = pages.len();
    for (index, page) in pages.iter_mut().enumerate() {
        page[0] = format!("{}/{} {}", index + 1, page_count, page[0]);
    }

    let mut page_index = 0usize;
    let mut encoder =
        encoder_navigation::EncoderNavigation::new(encoder_a.is_high(), encoder_b.is_high());
    println!("> OLED results: page 1/{page_count}; turn encoder 1 to scroll");
    update(&mut filesystem.storage.flash, Some(&pages[page_index]));
    loop {
        update(&mut filesystem.storage.flash, None);
        if let Some(clockwise) = encoder.update(encoder_a.is_high(), encoder_b.is_high()) {
            let next = encoder_navigation::scroll(page_index, page_count, clockwise);
            if next != page_index {
                page_index = next;
                println!("> OLED results: page {}/{}", page_index + 1, page_count);
                update(&mut filesystem.storage.flash, Some(&pages[page_index]));
            }
        }
        Timer::after(Duration::from_millis(1)).await;
    }
}
