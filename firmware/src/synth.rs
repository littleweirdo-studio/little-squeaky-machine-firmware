extern crate alloc;

use alloc::{string::String, sync::Arc, vec};

use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{
    dma_circular_buffers,
    i2s::master::{Channels, Config, DataFormat, I2s},
    peripherals::Peripherals,
    system::Cpu,
    time::{Instant, Rate},
};
use esp_println::println;
use esp_storage::FlashStorage;
use little_weirdo::effects::filter::{FilterSlope, KindOfFilter};
use little_weirdo::synth::noise::NoiseKind;
use little_weirdo::{
    math,
    synth::{
        self, Synth,
        data::{
            patches::{BoxedPatch, BoxedPatches},
            waveforms::{BoxedWaveform, BoxedWaveforms},
        },
        patch::{Patch, SynthMode},
    },
    wavetable::{
        data::patches::BoxedSamplerPatches,
        sample_voice::{BoxedSample, BoxedSamples},
    },
};

use little_weirdo_filesystem::WeirdoFileSystem;
use midi_msg::Channel;
use serde::Deserialize;
use serde::Serialize;

use crate::notifications::{
    notify_bitcrunch_settings, notify_delay_setting, notify_delay_settings,
    notify_envelope_parameters, notify_filter_setting, notify_filter_settings,
    notify_flanger_setting, notify_flanger_settings, notify_fm_setting, notify_fm_settings,
    notify_lfo_setting, notify_lfo_settings, notify_machine_mode, notify_mix_settings,
    notify_overdrive_setting, notify_overdrive_settings, notify_patch_save_result,
    notify_routing_setting, notify_routing_settings, notify_voice_parameters, notify_voice_tuning,
    sync_effect_switches,
};

use crate::{
    MIDI_MESSAGE_CHANNEL, MIX_INPUT, PATCH_SAVE_DMA_PAUSE_CHANNEL, PATCH_SAVE_DMA_PAUSED_CHANNEL,
    PATCH_SAVE_DMA_RESUME_CHANNEL, PATCH_SAVE_DMA_RESUMED_CHANNEL, PATCH_SAVE_REQUEST_CHANNEL,
    PATCH_SAVE_RESULT_CHANNEL,
    codec::{CODEC_FILTER_SIGNAL, CodecFilterConfiguration, CodecFilterSlope, CodecFilterType},
    mapping::{
        BITCRUNCH_ENABLE_CONTROL, BITCRUNCH_QUANTIZE_STEP_CONTROL,
        BITCRUNCH_SAMPLE_HOLD_INTERVAL_CONTROL, BITCRUNCH_STATUS_CONTROL, DELAY_ENABLE_CONTROL,
        DELAY_FEEDBACK_CONTROL, DELAY_MIX_CONTROL, DELAY_STATUS_CONTROL, DELAY_TIME_CONTROL,
        ENVELOPE_CONTROL, FILTER_CUTOFF_CONTROL, FILTER_ENABLE_CONTROL, FILTER_KIND_CONTROL,
        FILTER_RESONANCE_CONTROL, FILTER_SLOPE_CONTROL, FILTER_SOURCE_CONTROL,
        FILTER_STATUS_CONTROL, FLANGER_BASE_DELAY_CONTROL, FLANGER_DEPTH_CONTROL,
        FLANGER_ENABLE_CONTROL, FLANGER_MIX_CONTROL, FLANGER_RATE_CONTROL, FLANGER_STATUS_CONTROL,
        FM_CARRIER_WAVEFORM_CONTROL, FM_DEPTH_CONTROL, FM_RATIO_CONTROL, FM_STATUS_CONTROL,
        FM_WAVEFORM_CONTROL, LFO_STATUS_CONTROL, LFO1_TIME_CONTROL, LFO1_WAVEFORM_CONTROL,
        LFO2_TIME_CONTROL, LFO2_WAVEFORM_CONTROL, LFO3_TIME_CONTROL, LFO3_WAVEFORM_CONTROL,
        LFO4_TIME_CONTROL, LFO4_WAVEFORM_CONTROL, MACHINE_FM_TOGGLE_CONTROL, MACHINE_MODE_CONTROL,
        MACHINE_MODE_STATUS_CONTROL, MIX_GAIN_CONTROL, MIX_PAN_CONTROL, MIX_REFRESH_CONTROL,
        OVERDRIVE_ENABLE_CONTROL, OVERDRIVE_KIND_CONTROL, OVERDRIVE_STATUS_CONTROL,
        OVERDRIVE_THRESHOLD_CONTROL, PATCH_SAVE_CONTROL, PATCH_SAVE_INDEX_HIGH_CONTROL,
        ROUTING_AMOUNT_CONTROL, ROUTING_BALANCE_CONTROL, ROUTING_FILTER_CONTROL,
        ROUTING_FREQ_CONTROL, ROUTING_STATUS_CONTROL, VOICE_GAIN_CONTROL, VOICE_GLIDE_CONTROL,
        VOICE_NOISE_CONTROL, VOICE_SELECT_CONTROL, VOICE_STATUS_CONTROL, VOICE_TUNING_CONTROL,
        VOICE_WAVEFORM_CONTROL, envelope_time_ms,
    },
    sensor_control::pitch_offset,
    voice_selection::{
        EnvelopeCommand, FmWaveformSelection, VoiceSelection, envelope_values, routed_envelope,
        step_envelope_value, step_tuning,
    },
};

fn step_machine_mode(mode: SynthMode, clockwise: bool) -> SynthMode {
    match (mode, clockwise) {
        (SynthMode::Mono, true) | (SynthMode::QuadPoly, false) => SynthMode::BiPoly,
        (SynthMode::BiPoly, true) | (SynthMode::OctoPoly, false) => SynthMode::QuadPoly,
        (SynthMode::QuadPoly, true) | (SynthMode::Mono, false) => SynthMode::OctoPoly,
        (SynthMode::OctoPoly, true) | (SynthMode::BiPoly, false) => SynthMode::Mono,
    }
}

#[cfg(test)]
#[path = "../tests/unit/synth_machine_mode_tests.rs"]
mod machine_mode_tests;

fn lfo_control_index(control: u8) -> Option<u8> {
    match control {
        LFO1_WAVEFORM_CONTROL => Some(0),
        LFO1_TIME_CONTROL => Some(1),
        LFO2_WAVEFORM_CONTROL => Some(2),
        LFO2_TIME_CONTROL => Some(3),
        LFO3_WAVEFORM_CONTROL => Some(4),
        LFO3_TIME_CONTROL => Some(5),
        LFO4_WAVEFORM_CONTROL => Some(6),
        LFO4_TIME_CONTROL => Some(7),
        _ => None,
    }
}

fn step_lfo_time(time: u16, clockwise: bool) -> u16 {
    if clockwise {
        time.saturating_add(1)
    } else {
        time.saturating_sub(1)
    }
}

fn step_lfo_waveform(waveform: u8, count: usize, clockwise: bool) -> Option<u8> {
    let count = count.min(u8::MAX as usize + 1);
    if count == 0 {
        return None;
    }
    let current = waveform as usize % count;
    Some(if clockwise {
        ((current + 1) % count) as u8
    } else {
        ((current + count - 1) % count) as u8
    })
}

#[cfg(test)]
#[path = "../tests/unit/synth_lfo_tests.rs"]
mod lfo_tests;

fn step_lfo_source(source: i8, clockwise: bool) -> i8 {
    let source = source.clamp(-1, 3);
    if clockwise {
        if source == 3 { -1 } else { source + 1 }
    } else if source == -1 {
        3
    } else {
        source - 1
    }
}

fn step_lfo_amount(amount: u16, clockwise: bool) -> u16 {
    let amount = amount.min(300);
    if clockwise {
        amount.saturating_add(3).min(300)
    } else {
        amount.saturating_sub(3)
    }
}

#[cfg(test)]
#[path = "../tests/unit/synth_routing_tests.rs"]
mod routing_tests;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct SoundBank {
    pub name: String,
    pub amount_of_patches: u16,
    pub amount_of_waveforms: u16,
    pub amount_of_samples: u16,
    pub amound_of_sampler_patches: u16,
}

pub struct PatchSaveRequest {
    pub patch_index: u16,
    pub patch: Patch,
}

pub struct PatchSaveResult {
    pub patch_index: u16,
    pub patch: Option<Patch>,
}

const BITCRUNCH_QUANTIZE_STEPS: [u16; 8] = [8, 16, 32, 64, 128, 256, 512, 1024];

fn step_bitcrunch_quantize_step(current: u16, increase: bool) -> u16 {
    let mut index = 0;
    for candidate in 1..BITCRUNCH_QUANTIZE_STEPS.len() {
        if current.abs_diff(BITCRUNCH_QUANTIZE_STEPS[candidate])
            < current.abs_diff(BITCRUNCH_QUANTIZE_STEPS[index])
        {
            index = candidate;
        }
    }

    let next = if increase {
        (index + 1).min(BITCRUNCH_QUANTIZE_STEPS.len() - 1)
    } else {
        index.saturating_sub(1)
    };
    BITCRUNCH_QUANTIZE_STEPS[next]
}

fn step_bitcrunch_sample_hold_interval(current: u8, increase: bool) -> u8 {
    if increase {
        current.clamp(1, 10).saturating_add(1).min(10)
    } else {
        current.clamp(1, 10).saturating_sub(1).max(1)
    }
}

fn balance_lfo_active(source: i8) -> bool {
    matches!(source, 0..=3)
}

fn notify_codec_filter_state(synth: &mut Synth) {
    let config = synth.control().filter_config(true);
    let cutoff = if config.enabled {
        synth
            .control()
            .lfo_filter_cutoff()
            .unwrap_or(config.cutoff_frequency)
    } else {
        config.cutoff_frequency
    };
    notify_codec_filter(synth, cutoff);
}

fn notify_codec_filter_state_with_cutoff(synth: &mut Synth, cutoff: u16) {
    notify_codec_filter(synth, cutoff);
}

fn tilt_voice_group(index: usize) -> little_weirdo::synth::control::VoiceGroup {
    use little_weirdo::synth::control::VoiceGroup;

    match index {
        0 => VoiceGroup::MonoFirst,
        1 => VoiceGroup::MonoSecond,
        2 => VoiceGroup::MonoThird,
        3 => VoiceGroup::MonoFourth,
        4 => VoiceGroup::MonoFifth,
        5 => VoiceGroup::MonoSixth,
        6 => VoiceGroup::MonoSeventh,
        _ => VoiceGroup::MonoEighth,
    }
}

fn apply_tilt_pitch_offset(synth: &mut Synth, base_detune: &[i8; 8], offset: i8) {
    for (index, base) in base_detune.iter().enumerate() {
        synth
            .control()
            .set_voices_detune(tilt_voice_group(index), base.saturating_add(offset));
    }
}

fn notify_codec_filter(synth: &mut Synth, cutoff: u16) {
    let config = synth.control().filter_config(true);
    let filter_type = match config.kind_of_filter {
        KindOfFilter::Low => CodecFilterType::LowPass,
        KindOfFilter::High => CodecFilterType::HighPass,
        KindOfFilter::Band => CodecFilterType::BandPass,
        KindOfFilter::Notch => CodecFilterType::Notch,
        KindOfFilter::LowShelf => CodecFilterType::LowShelf,
        KindOfFilter::HighShelf => CodecFilterType::HighShelf,
    };
    let slope = match config.slope {
        FilterSlope::Db12 => CodecFilterSlope::Db12,
        FilterSlope::Db24 => CodecFilterSlope::Db24,
    };
    CODEC_FILTER_SIGNAL.signal(CodecFilterConfiguration {
        enabled: config.enabled,
        cutoff,
        resonance: config.resonance,
        filter_type,
        slope,
    });
}

fn apply_mix_pan(left: i16, right: i16, pan: i8, lfo_active: bool) -> [i16; 2] {
    if lfo_active {
        return [left, right];
    }
    // Replace the synth's balance stage using its full-level output channel.
    let mono = if (left as i32).abs() >= (right as i32).abs() {
        left
    } else {
        right
    };
    let left_percentage = (100 - pan.max(0)) as i16;
    let right_percentage = (100 + pan.min(0)) as i16;
    [
        math::percentage(mono, left_percentage),
        math::percentage(mono, right_percentage),
    ]
}

#[cfg(test)]
#[path = "../tests/unit/synth_balance_tests.rs"]
mod balance_tests;

pub fn synth_loop() {
    const SAMPLE_RATE: u32 = 44100;
    const AMOUNT_OF_SAMPLES_BUFFERING: usize = 1100;
    const BUFFER_SIZE: usize = 4 * AMOUNT_OF_SAMPLES_BUFFERING;
    const DMA_STATS_ENABLED: bool = false;
    const DMA_DIAGNOSTICS_INTERVAL_US: u64 = 5_000_000;
    const DMA_RESTART_CORRELATION_US: u64 = 2_000_000;
    const DMA_RECOVERY_COOLDOWN_US: u64 = 100_000;

    esp_println::println!(
        "-:= > Starting Little Weirdo on core {}",
        Cpu::current() as usize
    );

    // ✅ Steal peripherals ONCE
    let peripherals = unsafe { Peripherals::steal() };

    let storage = FlashStorage::new(peripherals.FLASH);
    let mut filesystem: WeirdoFileSystem<FlashStorage> =
        WeirdoFileSystem::new(storage, 0x00220000, 0x200000);

    //get settings

    let mut buf = vec![0u8; 256];

    let _ = filesystem.read_key_value(000, buf.as_mut_slice());
    let sound_bank: SoundBank = postcard::from_bytes(&buf).unwrap();

    println!("Soundbank Loaded = {}", sound_bank.name);

    let mut wt_on_heap = BoxedWaveforms::new();
    let mut wt_read_buffer = vec![0u8; 1200];
    for wt in 0..sound_bank.amount_of_waveforms as u32 {
        //        println!("key = {:?}", wt);
        let _ = filesystem
            .read_key_value(700 + wt, wt_read_buffer.as_mut_slice())
            .unwrap();
        wt_on_heap.add(BoxedWaveform::new(&wt_read_buffer));
    }
    let wt = Arc::new(wt_on_heap);

    let mut samples_on_heap = BoxedSamples::new();

    for wt in 0..sound_bank.amount_of_samples as u32 {
        //   println!("Load Sample from flash and create it with ID {}", wt);
        let size_of_value = filesystem.size_of_key_value(900 + wt).unwrap();
        let mut sample: vec::Vec<u8> = vec![0u8; size_of_value as usize]; //vec::Vec::with_capacity(size_of_value as usize);

        let _length_of_sample = filesystem
            .read_key_value(900 + wt, sample.as_mut_slice())
            .unwrap();
        samples_on_heap.add(BoxedSample::new(sample));
    }

    let _sp = Arc::new(samples_on_heap);

    let mut patches_on_heap = BoxedPatches::new();
    let mut patch_read_buffer = vec![0u8; 512];
    for pt in 0..sound_bank.amount_of_patches as u32 {
        let length_of_patch = filesystem
            .read_key_value(100 + pt, &mut patch_read_buffer)
            .unwrap();
        let patch = Patch::from_postcard(&patch_read_buffer[..length_of_patch as usize]).unwrap();
        println!("patch {}", patch.name);
        patches_on_heap.add(BoxedPatch::new(patch));
    }

    let patches = Arc::new(patches_on_heap);

    //

    let sampler_patches_on_heap = BoxedSamplerPatches::new();
    let mut sampler_patch_read_buffer = vec![0u8; 50];
    for pt in 0..sound_bank.amound_of_sampler_patches as u32 {
        let _length_of_patch = filesystem
            .read_key_value(200 + pt, &mut sampler_patch_read_buffer)
            .unwrap();
        // let patch: sampler::patch::Patch =
        //     postcard::from_bytes(&sampler_patch_read_buffer[..length_of_patch as usize]).unwrap();
        // println!("sampler patch {}", patch.name);
        // sampler_patches_on_heap.add(BoxedSamplerPatch::new(patch));
    }

    let _sampler_patches = Arc::new(sampler_patches_on_heap);

    esp_println::println!("-:= > \n{}-:= >", esp_alloc::HEAP.stats());

    let mut synth: synth::Synth = Synth::new(SAMPLE_RATE as u16, 0, patches, Arc::clone(&wt));
    synth.set_filter_cache_capacity(512).unwrap();

    let initial_patch = synth.control().get_current_patch();
    let mut tilt_pitch_base_detune =
        core::array::from_fn(|index| initial_patch.voices[index].detune);
    let mut filter_enabled = synth.control().filter_settings().0;
    let mut external_filter = initial_patch.external_filter;
    let mut tilt_pitch_offset = 0i8;
    sync_effect_switches(&mut synth, filter_enabled);
    crate::mapping::update_fm_enabled(synth.control().fm_settings().0);
    notify_codec_filter_state(&mut synth);
    let mut last_lfo_codec_cutoff: Option<u16> = None;
    let mut mix_pan = initial_patch.mixer_config.balance;
    let mut lfo_balance_active = balance_lfo_active(initial_patch.routering_config.lfo_to_balance);
    let mut patch_save_index_high = 0u8;
    let mut selected_voice = VoiceSelection::default();
    let mut fm_waveform_selection = FmWaveformSelection::default();
    let mut selected_envelope = VoiceSelection::default();
    crate::GROUP_ENVELOPE_ENABLED.store(
        selected_envelope.group(&initial_patch) != little_weirdo::synth::control::VoiceGroup::All,
        core::sync::atomic::Ordering::Release,
    );
    notify_mix_settings(&mut synth, mix_pan);

    let (rx_buffer, rx_descriptors, tx_buffer, tx_descriptors) =
        dma_circular_buffers!(BUFFER_SIZE, BUFFER_SIZE);

    let dma_channel = peripherals.DMA_CH0;

    let mut i2s = I2s::new(
        peripherals.I2S0,
        dma_channel,
        Config::new_tdm_philips()
            .with_signal_loopback(true)
            .with_sample_rate(Rate::from_hz(44100))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::STEREO),
    )
    .unwrap();

    i2s = i2s.with_mclk(peripherals.GPIO42);

    let mut i2s_tx = i2s
        .i2s_tx
        .with_bclk(peripherals.GPIO40)
        .with_ws(peripherals.GPIO41)
        .with_dout(peripherals.GPIO38)
        .build(tx_descriptors);

    let mut i2s_rx = i2s
        .i2s_rx
        .with_din(peripherals.GPIO39)
        .build(rx_descriptors);

    esp_println::println!(
        "-:= > Starting LttL Weirdɵ DMA transfer with a {} ms buffer",
        (AMOUNT_OF_SAMPLES_BUFFERING * 1000 / SAMPLE_RATE as usize * 1000) / 1000
    );

    let mut buffer = [0u8; BUFFER_SIZE];
    let mut buffer_receiver = [0u8; BUFFER_SIZE];
    let mut midi_message_receiver = MIDI_MESSAGE_CHANNEL.subscriber().unwrap();

    // ✅ Allocate synth output buffer once (Stereo 16-bit)
    let mut synth_buffer = [0i16; AMOUNT_OF_SAMPLES_BUFFERING * 2];

    // ✅ Start DMA ONCE outside the loop
    let mut transfer = match i2s_tx.write_dma_circular(tx_buffer) {
        Ok(t) => t,
        Err(e) => {
            println!("Failed to start TX DMA: {:?}", e);
            return;
        }
    };
    let mut receiver = match i2s_rx.read_dma_circular(rx_buffer) {
        Ok(r) => r,
        Err(e) => {
            println!("Failed to start RX DMA: {:?}", e);
            return;
        }
    };

    let mut diagnostics_started = Instant::now();
    let mut diagnostic_check_iterations = 0u16;
    let mut tx_dma_late_count = 0u32;
    let mut tx_dma_error_count = 0u32;
    let mut tx_push_error_count = 0u32;
    let mut rx_dma_error_count = 0u32;
    let mut rx_dma_late_count = 0u32;
    let mut dma_recovery_count = 0u32;
    let mut dma_recovery_throttled_count = 0u32;
    let mut midi_message_count = 0u32;
    let mut midi_cc_count = 0u32;
    let mut max_midi_backlog = 0u64;
    let mut max_midi_drain_us = 0u32;
    let mut max_audio_batch_us = 0u32;
    let mut patch_save_dma_restarts = 0u32;
    let mut late_after_patch_save_restart = 0u32;
    let mut last_dma_restart: Option<Instant> = None;
    let mut last_dma_recovery: Option<Instant> = None;

    loop {
        while let Ok(result) = PATCH_SAVE_RESULT_CHANNEL.try_receive() {
            if let Some(patch) = result.patch {
                if !synth
                    .control()
                    .replace_stored_patch(result.patch_index as u8, patch)
                {
                    println!(
                        "patch save failed to update in-memory patch {}",
                        result.patch_index
                    );
                }
            }
        }

        if PATCH_SAVE_DMA_PAUSE_CHANNEL.try_receive().is_ok() {
            // Stop the circular streams before the other core is parked for flash access.
            if let Err(error) = transfer.stop() {
                println!("I2S TX DMA stop failed before patch save: {:?}", error);
            }
            drop(receiver);
            println!("I2S DMA stopped for patch save");
            if PATCH_SAVE_DMA_PAUSED_CHANNEL.try_send(()).is_err() {
                println!("I2S DMA pause acknowledgement channel full");
            }
            while PATCH_SAVE_DMA_RESUME_CHANNEL.try_receive().is_err() {
                core::hint::spin_loop();
            }

            transfer = match i2s_tx.write_dma_circular(tx_buffer) {
                Ok(transfer) => transfer,
                Err(error) => {
                    println!("I2S TX DMA restart failed after patch save: {:?}", error);
                    if PATCH_SAVE_DMA_RESUMED_CHANNEL.try_send(false).is_err() {
                        println!("I2S DMA restart status channel full");
                    }
                    return;
                }
            };
            receiver = match i2s_rx.read_dma_circular(rx_buffer) {
                Ok(receiver) => receiver,
                Err(error) => {
                    println!("I2S RX DMA restart failed after patch save: {:?}", error);
                    if let Err(stop_error) = transfer.stop() {
                        println!("I2S TX DMA stop after RX restart failure: {:?}", stop_error);
                    }
                    if PATCH_SAVE_DMA_RESUMED_CHANNEL.try_send(false).is_err() {
                        println!("I2S DMA restart status channel full");
                    }
                    return;
                }
            };
            println!("I2S DMA restarted after patch save");
            if DMA_STATS_ENABLED {
                patch_save_dma_restarts = patch_save_dma_restarts.saturating_add(1);
                last_dma_restart = Some(Instant::now());
            }
            last_dma_recovery = None;
            if PATCH_SAVE_DMA_RESUMED_CHANNEL.try_send(true).is_err() {
                println!("I2S DMA restart status channel full");
            }
        }

        let midi_drain_started = if DMA_STATS_ENABLED {
            let midi_backlog = midi_message_receiver.available();
            max_midi_backlog = max_midi_backlog.max(midi_backlog);
            (midi_backlog > 0).then(Instant::now)
        } else {
            None
        };
        while midi_message_receiver.available() > 0 {
            if let Some(event) = midi_message_receiver.try_next_message_pure() {
                let msg = event.message;
                if DMA_STATS_ENABLED {
                    midi_message_count = midi_message_count.saturating_add(1);
                    if matches!(
                        &msg,
                        midi_msg::MidiMsg::ChannelVoice {
                            msg: midi_msg::ChannelVoiceMsg::ControlChange { .. },
                            ..
                        }
                    ) {
                        midi_cc_count = midi_cc_count.saturating_add(1);
                    }
                }
                if let midi_msg::MidiMsg::ChannelVoice { channel, msg } = msg {
                    match channel {
                        Channel::Ch2 | Channel::Ch1 => match msg {
                            midi_msg::ChannelVoiceMsg::ProgramChange { program } => {
                                synth.load_patch(program);
                                tilt_pitch_offset = 0;
                                let patch = synth.control().get_current_patch();
                                tilt_pitch_base_detune =
                                    core::array::from_fn(|index| patch.voices[index].detune);
                                filter_enabled = synth.control().filter_settings().0;
                                external_filter = patch.external_filter;
                                last_lfo_codec_cutoff = None;
                                notify_codec_filter_state(&mut synth);
                                notify_filter_settings(&mut synth, filter_enabled, external_filter);
                                sync_effect_switches(&mut synth, filter_enabled);
                                selected_voice = VoiceSelection::default();
                                fm_waveform_selection = FmWaveformSelection::default();
                                selected_envelope = VoiceSelection::default();
                                crate::GROUP_ENVELOPE_ENABLED.store(
                                    selected_envelope.group(&patch)
                                        != little_weirdo::synth::control::VoiceGroup::All,
                                    core::sync::atomic::Ordering::Release,
                                );
                                mix_pan = patch.mixer_config.balance;
                                lfo_balance_active =
                                    balance_lfo_active(patch.routering_config.lfo_to_balance);
                                notify_mix_settings(&mut synth, mix_pan);
                                notify_machine_mode(&mut synth);
                                notify_fm_settings(&mut synth);
                                notify_voice_parameters(
                                    &mut synth,
                                    selected_voice.group(&patch),
                                    fm_waveform_selection,
                                );
                                notify_envelope_parameters(
                                    &mut synth,
                                    selected_envelope.group(&patch),
                                );
                            }
                            midi_msg::ChannelVoiceMsg::NoteOn { note, velocity } => {
                                synth.note_on(note, velocity);
                            }
                            midi_msg::ChannelVoiceMsg::NoteOff { note, .. } => {
                                synth.note_off(note);
                            }
                            midi_msg::ChannelVoiceMsg::ControlChange { control } => {
                                match crate::midi_input::normalize_control(control, event.local) {
                                    midi_msg::ControlChange::Volume(volume) => {
                                        synth.control().change_main_volume(volume as u8);
                                        notify_mix_settings(&mut synth, mix_pan);
                                    }
                                    midi_msg::ControlChange::SoundControl1(value) => {
                                        let previous = synth.control().filter_settings().1;
                                        synth.control().change_cutoff(value);
                                        let cutoff = synth.control().filter_settings().1;
                                        if !event.local {
                                            notify_filter_setting(
                                                &mut synth,
                                                1,
                                                filter_enabled,
                                                external_filter,
                                            );
                                        }
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                        if let Some(value) =
                                            crate::midi_output::PatchValue::changed_filter_cutoff(
                                                event.local,
                                                previous,
                                                cutoff,
                                            )
                                        {
                                            crate::midi_output::send_patch_value(channel, value);
                                        }
                                    }
                                    midi_msg::ControlChange::SoundControl2(value) => {
                                        synth.control().change_all_voices(value);
                                    }
                                    midi_msg::ControlChange::AttackTime(value) => {
                                        synth.control().change_all_envelopes(
                                            Some(envelope_time_ms(value)),
                                            None,
                                            None,
                                            None,
                                        );
                                        let patch = synth.control().get_current_patch();
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::DecayTime(value) => {
                                        synth.control().change_all_envelopes(
                                            None,
                                            Some(envelope_time_ms(value)),
                                            None,
                                            None,
                                        );
                                        let patch = synth.control().get_current_patch();
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::SoundControl3(value) => {
                                        synth.control().change_all_envelopes(
                                            None,
                                            None,
                                            Some(value.min(100) as i16),
                                            None,
                                        );
                                        let patch = synth.control().get_current_patch();
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::ReleaseTime(value) => {
                                        synth.control().change_all_envelopes(
                                            None,
                                            None,
                                            None,
                                            Some(envelope_time_ms(value)),
                                        );
                                        let patch = synth.control().get_current_patch();
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if event.local && control == ENVELOPE_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        match EnvelopeCommand::from_value(value) {
                                            Some(EnvelopeCommand::Adjust {
                                                parameter,
                                                clockwise,
                                            }) => {
                                                let group = selected_envelope.group(&patch);
                                                let current =
                                                    envelope_values(routed_envelope(&patch, group))
                                                        [usize::from(parameter)];
                                                let next = step_envelope_value(
                                                    current, parameter, clockwise,
                                                );
                                                let time = envelope_time_ms(next);
                                                synth.control().change_group_envelopes(
                                                    group,
                                                    (parameter == 0).then_some(time),
                                                    (parameter == 1).then_some(time),
                                                    (parameter == 2).then_some(i16::from(next)),
                                                    (parameter == 3).then_some(time),
                                                );
                                            }
                                            Some(EnvelopeCommand::Select) => {
                                                selected_envelope.toggle(&patch)
                                            }
                                            Some(EnvelopeCommand::ToggleReverse) => {
                                                let group = selected_envelope.group(&patch);
                                                let reversed = crate::voice_selection::routed_envelope_reversed(
                                                    &patch, group,
                                                );
                                                synth
                                                    .control()
                                                    .set_group_envelopes_reversed(group, !reversed);
                                            }
                                            Some(EnvelopeCommand::Refresh) => {}
                                            None => {
                                                println!("invalid envelope control value {}", value)
                                            }
                                        }
                                        let patch = synth.control().get_current_patch();
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == MACHINE_MODE_CONTROL =>
                                    {
                                        let mode =
                                            synth.control().get_current_patch().synth_config.mode;
                                        synth
                                            .control()
                                            .set_mode(step_machine_mode(mode, value != 0));
                                        selected_voice = VoiceSelection::default();
                                        fm_waveform_selection = FmWaveformSelection::default();
                                        selected_envelope = VoiceSelection::default();
                                        notify_machine_mode(&mut synth);
                                        let patch = synth.control().get_current_patch();
                                        crate::GROUP_ENVELOPE_ENABLED.store(
                                            selected_envelope.group(&patch)
                                                != little_weirdo::synth::control::VoiceGroup::All,
                                            core::sync::atomic::Ordering::Release,
                                        );
                                        notify_voice_parameters(
                                            &mut synth,
                                            selected_voice.group(&patch),
                                            fm_waveform_selection,
                                        );
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == MACHINE_MODE_STATUS_CONTROL =>
                                    {
                                        notify_machine_mode(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if event.local && control == MACHINE_FM_TOGGLE_CONTROL =>
                                    {
                                        if tilt_pitch_offset != 0 {
                                            apply_tilt_pitch_offset(
                                                &mut synth,
                                                &tilt_pitch_base_detune,
                                                0,
                                            );
                                            tilt_pitch_offset = 0;
                                        }
                                        let enabled = synth.control().fm_settings().0;
                                        synth.control().set_fm_enabled(!enabled);
                                        selected_voice = VoiceSelection::default();
                                        fm_waveform_selection = FmWaveformSelection::default();
                                        selected_envelope = VoiceSelection::default();
                                        let patch = synth.control().get_current_patch();
                                        tilt_pitch_base_detune = core::array::from_fn(|index| {
                                            patch.voices[index].detune
                                        });
                                        crate::GROUP_ENVELOPE_ENABLED.store(
                                            selected_envelope.group(&patch)
                                                != little_weirdo::synth::control::VoiceGroup::All,
                                            core::sync::atomic::Ordering::Release,
                                        );
                                        notify_machine_mode(&mut synth);
                                        notify_fm_settings(&mut synth);
                                        notify_voice_parameters(
                                            &mut synth,
                                            selected_voice.group(&patch),
                                            fm_waveform_selection,
                                        );
                                        notify_envelope_parameters(
                                            &mut synth,
                                            selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if lfo_control_index(control).is_some() =>
                                    {
                                        let id = lfo_control_index(control).unwrap();
                                        let lfo_index = id / 2;
                                        let mut config = synth.control().get_current_patch().lfos
                                            [lfo_index as usize];
                                        let previous = config;
                                        if id % 2 == 0 {
                                            if let Some(waveform) = step_lfo_waveform(
                                                config.soundbank_index,
                                                sound_bank.amount_of_waveforms as usize,
                                                value != 0,
                                            ) {
                                                config.soundbank_index = waveform;
                                            } else {
                                                println!(
                                                    "LFO waveform selection unavailable: no waveforms"
                                                );
                                            }
                                        } else {
                                            config.time = step_lfo_time(config.time, value != 0);
                                        }
                                        if config.soundbank_index != previous.soundbank_index
                                            || config.time != previous.time
                                        {
                                            synth.control().change_lfo(
                                                lfo_index,
                                                config.soundbank_index,
                                                config.time,
                                            );
                                        }
                                        notify_lfo_setting(config, id);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == LFO_STATUS_CONTROL =>
                                    {
                                        if value <= 1 {
                                            notify_lfo_settings(&mut synth, value);
                                        } else {
                                            println!("invalid LFO menu pair {}", value);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if matches!(
                                            control,
                                            ROUTING_FILTER_CONTROL
                                                | ROUTING_FREQ_CONTROL
                                                | ROUTING_AMOUNT_CONTROL
                                                | ROUTING_BALANCE_CONTROL
                                        ) =>
                                    {
                                        let mut routing =
                                            synth.control().get_current_patch().routering_config;
                                        let clockwise = value != 0;
                                        let id = match control {
                                            ROUTING_FILTER_CONTROL => {
                                                routing.lfo_to_filter = step_lfo_source(
                                                    routing.lfo_to_filter,
                                                    clockwise,
                                                );
                                                0
                                            }
                                            ROUTING_FREQ_CONTROL => {
                                                routing.lfo_to_freq =
                                                    step_lfo_source(routing.lfo_to_freq, clockwise);
                                                1
                                            }
                                            ROUTING_AMOUNT_CONTROL => {
                                                routing.lfo_to_freq_amount = step_lfo_amount(
                                                    routing.lfo_to_freq_amount,
                                                    clockwise,
                                                );
                                                2
                                            }
                                            ROUTING_BALANCE_CONTROL => {
                                                routing.lfo_to_balance = step_lfo_source(
                                                    routing.lfo_to_balance,
                                                    clockwise,
                                                );
                                                3
                                            }
                                            _ => unreachable!(),
                                        };
                                        synth.control().set_lfo_routing(
                                            routing.lfo_to_filter,
                                            routing.lfo_to_freq,
                                            routing.lfo_to_freq_amount,
                                            routing.lfo_to_balance,
                                        );
                                        lfo_balance_active =
                                            balance_lfo_active(routing.lfo_to_balance);
                                        notify_routing_setting(&mut synth, id);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == ROUTING_STATUS_CONTROL =>
                                    {
                                        notify_routing_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == FILTER_ENABLE_CONTROL =>
                                    {
                                        synth.control().toggle_filter();
                                        filter_enabled = synth.control().filter_settings().0;
                                        notify_filter_setting(
                                            &mut synth,
                                            0,
                                            filter_enabled,
                                            external_filter,
                                        );
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FILTER_CUTOFF_CONTROL =>
                                    {
                                        let previous = synth.control().filter_settings().1;
                                        crate::filter_control::adjust_cutoff(
                                            &mut synth,
                                            value != 0,
                                            event.local,
                                        );
                                        notify_filter_setting(
                                            &mut synth,
                                            1,
                                            filter_enabled,
                                            external_filter,
                                        );
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                        let cutoff = synth.control().filter_settings().1;
                                        if let Some(value) =
                                            crate::midi_output::PatchValue::changed_filter_cutoff(
                                                event.local,
                                                previous,
                                                cutoff,
                                            )
                                        {
                                            crate::midi_output::send_patch_value(channel, value);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == crate::mapping::TILT_FILTER_CONTROL =>
                                    {
                                        crate::filter_control::set_tilt_cutoff(&mut synth, value);
                                        notify_filter_setting(
                                            &mut synth,
                                            1,
                                            filter_enabled,
                                            external_filter,
                                        );
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == crate::mapping::TILT_PITCH_CONTROL =>
                                    {
                                        let next_offset = pitch_offset(value);
                                        if next_offset != tilt_pitch_offset {
                                            apply_tilt_pitch_offset(
                                                &mut synth,
                                                &tilt_pitch_base_detune,
                                                next_offset,
                                            );
                                            tilt_pitch_offset = next_offset;
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FILTER_RESONANCE_CONTROL =>
                                    {
                                        synth.control().adjust_filter_resonance(value != 0);
                                        notify_filter_setting(
                                            &mut synth,
                                            2,
                                            filter_enabled,
                                            external_filter,
                                        );
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FILTER_KIND_CONTROL =>
                                    {
                                        synth.control().cycle_filter_kind(value != 0);
                                        notify_filter_setting(
                                            &mut synth,
                                            3,
                                            filter_enabled,
                                            external_filter,
                                        );
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == FILTER_SLOPE_CONTROL =>
                                    {
                                        crate::filter_control::cycle_slope(&mut synth);
                                        notify_filter_setting(
                                            &mut synth,
                                            4,
                                            filter_enabled,
                                            external_filter,
                                        );
                                        if external_filter {
                                            notify_codec_filter_state(&mut synth);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FILTER_SOURCE_CONTROL =>
                                    {
                                        external_filter = value != 0;
                                        synth.control().set_external_filter(external_filter);
                                        filter_enabled = synth.control().filter_settings().0;
                                        notify_filter_settings(
                                            &mut synth,
                                            filter_enabled,
                                            external_filter,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == FILTER_STATUS_CONTROL =>
                                    {
                                        notify_filter_settings(
                                            &mut synth,
                                            filter_enabled,
                                            external_filter,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == OVERDRIVE_ENABLE_CONTROL =>
                                    {
                                        synth.control().toggle_overdrive();
                                        notify_overdrive_setting(&mut synth, 0);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == OVERDRIVE_KIND_CONTROL =>
                                    {
                                        synth.control().cycle_overdrive_kind(value != 0);
                                        notify_overdrive_setting(&mut synth, 1);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == OVERDRIVE_THRESHOLD_CONTROL =>
                                    {
                                        synth.control().adjust_overdrive_threshold(value != 0);
                                        notify_overdrive_setting(&mut synth, 2);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == OVERDRIVE_STATUS_CONTROL =>
                                    {
                                        notify_overdrive_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == DELAY_ENABLE_CONTROL =>
                                    {
                                        synth.control().toggle_delay();
                                        notify_delay_setting(&mut synth, 0);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == DELAY_TIME_CONTROL =>
                                    {
                                        synth.control().adjust_delay_time(value != 0);
                                        notify_delay_setting(&mut synth, 1);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == DELAY_MIX_CONTROL =>
                                    {
                                        synth.control().adjust_delay_mix(value != 0);
                                        notify_delay_setting(&mut synth, 2);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == DELAY_FEEDBACK_CONTROL =>
                                    {
                                        synth.control().adjust_delay_feedback(value != 0);
                                        notify_delay_setting(&mut synth, 3);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == DELAY_STATUS_CONTROL =>
                                    {
                                        notify_delay_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == FLANGER_ENABLE_CONTROL =>
                                    {
                                        synth.control().toggle_flanger();
                                        notify_flanger_setting(&mut synth, 0);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FLANGER_BASE_DELAY_CONTROL =>
                                    {
                                        synth.control().adjust_flanger_base_delay(value != 0);
                                        notify_flanger_setting(&mut synth, 1);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FLANGER_DEPTH_CONTROL =>
                                    {
                                        synth.control().adjust_flanger_depth(value != 0);
                                        notify_flanger_setting(&mut synth, 2);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FLANGER_RATE_CONTROL =>
                                    {
                                        synth.control().adjust_flanger_rate(value != 0);
                                        notify_flanger_setting(&mut synth, 3);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FLANGER_MIX_CONTROL =>
                                    {
                                        synth.control().adjust_flanger_mix(value != 0);
                                        notify_flanger_setting(&mut synth, 4);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == FLANGER_STATUS_CONTROL =>
                                    {
                                        notify_flanger_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == PATCH_SAVE_INDEX_HIGH_CONTROL =>
                                    {
                                        patch_save_index_high = value & 1;
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == PATCH_SAVE_CONTROL =>
                                    {
                                        let patch_index = ((patch_save_index_high as u16) << 7)
                                            | (value & 0x7F) as u16;
                                        let mut patch = synth.control().get_current_patch();
                                        if tilt_pitch_offset != 0 {
                                            for (index, voice) in
                                                patch.voices.iter_mut().enumerate()
                                            {
                                                voice.detune = tilt_pitch_base_detune[index];
                                            }
                                        }
                                        let request = PatchSaveRequest { patch_index, patch };
                                        if PATCH_SAVE_REQUEST_CHANNEL.try_send(request).is_err() {
                                            println!(
                                                "patch save request dropped: mapping queue full"
                                            );
                                            notify_patch_save_result(patch_index, false);
                                        }
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == BITCRUNCH_ENABLE_CONTROL =>
                                    {
                                        synth.control().toggle_bitcrunch();
                                        notify_bitcrunch_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == BITCRUNCH_STATUS_CONTROL =>
                                    {
                                        notify_bitcrunch_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == BITCRUNCH_QUANTIZE_STEP_CONTROL =>
                                    {
                                        let (_, current, _) = synth.control().bitcrunch_settings();
                                        synth.control().set_bitcrunch_quantize_step(
                                            step_bitcrunch_quantize_step(current, value != 0),
                                        );
                                        notify_bitcrunch_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == BITCRUNCH_SAMPLE_HOLD_INTERVAL_CONTROL =>
                                    {
                                        let (_, _, current) = synth.control().bitcrunch_settings();
                                        synth.control().set_bitcrunch_sample_hold_interval(
                                            step_bitcrunch_sample_hold_interval(
                                                current,
                                                value != 0,
                                            ),
                                        );
                                        notify_bitcrunch_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FM_CARRIER_WAVEFORM_CONTROL =>
                                    {
                                        synth.control().adjust_fm_carrier_waveform(value != 0);
                                        notify_fm_setting(&mut synth, 0);
                                        let patch = synth.control().get_current_patch();
                                        notify_voice_parameters(
                                            &mut synth,
                                            selected_voice.group(&patch),
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FM_WAVEFORM_CONTROL =>
                                    {
                                        synth.control().adjust_fm_modulator_waveform(value != 0);
                                        notify_fm_setting(&mut synth, 1);
                                        let patch = synth.control().get_current_patch();
                                        notify_voice_parameters(
                                            &mut synth,
                                            selected_voice.group(&patch),
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FM_RATIO_CONTROL =>
                                    {
                                        synth.control().adjust_fm_modulator_ratio(value != 0);
                                        notify_fm_setting(&mut synth, 2);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == FM_DEPTH_CONTROL =>
                                    {
                                        synth.control().adjust_fm_modulation_depth(value != 0);
                                        notify_fm_setting(&mut synth, 3);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == FM_STATUS_CONTROL =>
                                    {
                                        notify_fm_settings(&mut synth);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == VOICE_WAVEFORM_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        let group = selected_voice.group(&patch);
                                        if patch.fm_config.enabled {
                                            fm_waveform_selection.adjust(&mut synth, value != 0);
                                            notify_fm_setting(
                                                &mut synth,
                                                fm_waveform_selection as u8,
                                            );
                                        } else {
                                            let waveform_count = (sound_bank.amount_of_waveforms
                                                as usize)
                                                .min(u8::MAX as usize + 1);
                                            if waveform_count > 0 {
                                                let current = patch.voices
                                                    [group.representative_index()]
                                                .soundbank_index
                                                    as usize
                                                    % waveform_count;
                                                let next = if value != 0 {
                                                    (current + 1) % waveform_count
                                                } else {
                                                    (current + waveform_count - 1) % waveform_count
                                                };
                                                synth.control().change_voices(group, next as u8);
                                            }
                                        }
                                        notify_voice_parameters(
                                            &mut synth,
                                            group,
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == VOICE_GLIDE_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        let group = selected_voice.group(&patch);
                                        let voice = patch.voices[group.representative_index()];
                                        let current =
                                            if voice.glide { voice.glide_rate } else { 0 };
                                        let next = if value != 0 {
                                            current.saturating_add(1).min(127)
                                        } else {
                                            current.saturating_sub(1)
                                        };
                                        synth.control().set_voices_glide_enabled(group, next != 0);
                                        if next != 0 {
                                            synth.control().set_voices_glide_time(group, next);
                                        }
                                        notify_voice_parameters(
                                            &mut synth,
                                            group,
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == VOICE_NOISE_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        let group = selected_voice.group(&patch);
                                        let current =
                                            patch.voices[group.representative_index()].noise;
                                        let current = match current {
                                            NoiseKind::None => 0,
                                            NoiseKind::White => 1,
                                            NoiseKind::Pink => 2,
                                            NoiseKind::Brown => 3,
                                        };
                                        let next = match if value != 0 {
                                            (current + 1) % 4
                                        } else {
                                            (current + 3) % 4
                                        } {
                                            0 => NoiseKind::None,
                                            1 => NoiseKind::White,
                                            2 => NoiseKind::Pink,
                                            _ => NoiseKind::Brown,
                                        };
                                        synth.control().change_voices_noise(group, next);
                                        notify_voice_parameters(
                                            &mut synth,
                                            group,
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == VOICE_GAIN_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        let group = selected_voice.group(&patch);
                                        let current = patch.mixer_config.gain_voices
                                            [group.representative_index()];
                                        let next = if value != 0 {
                                            current.saturating_add(1).min(100)
                                        } else {
                                            current.saturating_sub(1)
                                        };
                                        synth.control().change_voices_volume(group, next);
                                        notify_voice_parameters(
                                            &mut synth,
                                            group,
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if event.local && control == VOICE_TUNING_CONTROL =>
                                    {
                                        if value > 3 {
                                            println!("invalid voice tuning command {}", value);
                                            continue;
                                        }
                                        if tilt_pitch_offset != 0 {
                                            apply_tilt_pitch_offset(
                                                &mut synth,
                                                &tilt_pitch_base_detune,
                                                0,
                                            );
                                            tilt_pitch_offset = 0;
                                        }
                                        let patch = synth.control().get_current_patch();
                                        let group = selected_voice.group(&patch);
                                        let voice = patch.voices[group.representative_index()];
                                        if value < 2 {
                                            synth.control().set_voices_detune(
                                                group,
                                                step_tuning(voice.detune, value % 2 != 0),
                                            );
                                        } else {
                                            synth.control().set_voices_freq_detune(
                                                group,
                                                step_tuning(voice.freq_detune, value % 2 != 0),
                                            );
                                        }
                                        let patch = synth.control().get_current_patch();
                                        tilt_pitch_base_detune = core::array::from_fn(|index| {
                                            patch.voices[index].detune
                                        });
                                        notify_voice_tuning(
                                            patch.voices[group.representative_index()],
                                            group,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == MIX_GAIN_CONTROL =>
                                    {
                                        crate::mix_control::adjust_digital_gain(
                                            &mut synth,
                                            value != 0,
                                        );
                                        notify_mix_settings(&mut synth, mix_pan);
                                    }
                                    midi_msg::ControlChange::CC { control, value }
                                        if control == MIX_PAN_CONTROL =>
                                    {
                                        mix_pan = if value != 0 {
                                            mix_pan.saturating_add(1).min(100)
                                        } else {
                                            mix_pan.saturating_sub(1).max(-100)
                                        };
                                        notify_mix_settings(&mut synth, mix_pan);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == MIX_REFRESH_CONTROL =>
                                    {
                                        notify_mix_settings(&mut synth, mix_pan);
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if control == VOICE_STATUS_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        notify_voice_parameters(
                                            &mut synth,
                                            selected_voice.group(&patch),
                                            fm_waveform_selection,
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, .. }
                                        if event.local && control == VOICE_SELECT_CONTROL =>
                                    {
                                        let patch = synth.control().get_current_patch();
                                        if patch.fm_config.enabled {
                                            fm_waveform_selection.toggle();
                                        } else {
                                            selected_voice.toggle(&patch);
                                        }
                                        notify_voice_parameters(
                                            &mut synth,
                                            selected_voice.group(&patch),
                                            fm_waveform_selection,
                                        );
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
        }
        if let Some(started) = midi_drain_started {
            if DMA_STATS_ENABLED {
                let elapsed_us = (Instant::now() - started).as_micros().min(u32::MAX as u64) as u32;
                max_midi_drain_us = max_midi_drain_us.max(elapsed_us);
            }
        }

        // 1. Always drain RX first to prevent buffer overflow & sample loss
        let mut rx_dma_error = None;
        let rx_bytes_popped = match receiver.available() {
            Ok(rx_avail) if rx_avail > 0 => {
                let safe_len = rx_avail.min(buffer_receiver.len());
                match receiver.pop(&mut buffer_receiver[..safe_len]) {
                    Ok(bytes_popped) => bytes_popped,
                    Err(error) => {
                        rx_dma_error = Some(error);
                        0
                    }
                }
            }
            Ok(_) => 0,
            Err(error) => {
                rx_dma_error = Some(error);
                0
            }
        };
        let rx_frames_total = rx_bytes_popped / 4;

        // 2. Check TX availability
        let mut tx_dma_error = None;
        let tx_avail = match transfer.available() {
            Ok(n) => n,
            Err(error @ esp_hal::dma::DmaError::Late) => {
                tx_dma_error = Some(error);
                if DMA_STATS_ENABLED
                    && last_dma_restart.is_some_and(|restart| {
                        (Instant::now() - restart).as_micros() <= DMA_RESTART_CORRELATION_US
                    })
                {
                    late_after_patch_save_restart = late_after_patch_save_restart.saturating_add(1);
                }
                0
            }
            Err(error) => {
                tx_dma_error = Some(error);
                0
            }
        };
        let tx_frames = tx_avail / 4;

        if DMA_STATS_ENABLED {
            if let Some(error) = rx_dma_error {
                rx_dma_error_count = rx_dma_error_count.saturating_add(1);
                if error == esp_hal::dma::DmaError::Late {
                    rx_dma_late_count = rx_dma_late_count.saturating_add(1);
                }
            }
            if let Some(error) = tx_dma_error {
                if error == esp_hal::dma::DmaError::Late {
                    tx_dma_late_count = tx_dma_late_count.saturating_add(1);
                } else {
                    tx_dma_error_count = tx_dma_error_count.saturating_add(1);
                }
            }
        }

        if rx_dma_error.is_some() || tx_dma_error.is_some() {
            let now = Instant::now();
            let recovery_allowed = last_dma_recovery.is_none_or(|last_recovery| {
                (now - last_recovery).as_micros() >= DMA_RECOVERY_COOLDOWN_US
            });

            if recovery_allowed {
                if let Err(error) = transfer.stop() {
                    println!("I2S TX DMA stop during recovery failed: {:?}", error);
                }
                drop(receiver);

                transfer = match i2s_tx.write_dma_circular(tx_buffer) {
                    Ok(transfer) => transfer,
                    Err(error) => {
                        println!("I2S TX DMA recovery restart failed: {:?}", error);
                        return;
                    }
                };
                receiver = match i2s_rx.read_dma_circular(rx_buffer) {
                    Ok(receiver) => receiver,
                    Err(error) => {
                        println!("I2S RX DMA recovery restart failed: {:?}", error);
                        if let Err(stop_error) = transfer.stop() {
                            println!(
                                "I2S TX DMA stop after RX recovery failure: {:?}",
                                stop_error
                            );
                        }
                        return;
                    }
                };

                if DMA_STATS_ENABLED {
                    dma_recovery_count = dma_recovery_count.saturating_add(1);
                }
                last_dma_recovery = Some(now);
            } else {
                if DMA_STATS_ENABLED {
                    dma_recovery_throttled_count = dma_recovery_throttled_count.saturating_add(1);
                }
            }
        }

        // 3. Copy & Push only what fits in TX
        if rx_dma_error.is_none() && tx_dma_error.is_none() && tx_frames > 0 && rx_frames_total > 0
        {
            let frames_to_push = tx_frames.min(rx_frames_total);
            let push_len = frames_to_push * 4;
            let audio_batch_started = DMA_STATS_ENABLED.then(Instant::now);

            // Direct slice copy avoids manual index math & endianness bugs
            //  buffer[..push_len].copy_from_slice(&buffer_receiver[..push_len]);
            for i in 0..frames_to_push {
                let base = i * 4;
                let [s_l, s_r] = synth.clock_and_output();
                let [s_l, s_r] = apply_mix_pan(s_l, s_r, mix_pan, lfo_balance_active);

                let mut out_l = s_l;
                let mut out_r = s_r;

                // Decode RX sample
                let rx_l = i16::from_le_bytes([buffer_receiver[base], buffer_receiver[base + 1]]);
                let rx_r =
                    i16::from_le_bytes([buffer_receiver[base + 2], buffer_receiver[base + 3]]);

                if MIX_INPUT {
                    out_l = (rx_l as i32 + s_l as i32).clamp(-32768, 32767) as i16;
                    out_r = (rx_r as i32 + s_r as i32).clamp(-32768, 32767) as i16;
                }

                // Encode to buffer
                buffer[base..base + 2].copy_from_slice(&out_l.to_le_bytes());
                buffer[base + 2..base + 4].copy_from_slice(&out_r.to_le_bytes());
            }

            if synth.control().filter_config(true).enabled {
                if let Some(cutoff) = synth.control().lfo_filter_cutoff() {
                    if last_lfo_codec_cutoff != Some(cutoff) {
                        last_lfo_codec_cutoff = Some(cutoff);
                        notify_codec_filter_state_with_cutoff(&mut synth, cutoff);
                    }
                } else if last_lfo_codec_cutoff.take().is_some() {
                    notify_codec_filter_state(&mut synth);
                }
            } else {
                last_lfo_codec_cutoff = None;
            }

            if transfer.push(&buffer[..push_len]).is_err() {
                if DMA_STATS_ENABLED {
                    tx_push_error_count = tx_push_error_count.saturating_add(1);
                }
            }
            if let Some(started) = audio_batch_started {
                let elapsed_us = (Instant::now() - started).as_micros().min(u32::MAX as u64) as u32;
                max_audio_batch_us = max_audio_batch_us.max(elapsed_us);
            }
        }
        // If tx_frames == 0, we simply loop back. RX was already drained, so no data is lost.

        if DMA_STATS_ENABLED {
            diagnostic_check_iterations += 1;
            if diagnostic_check_iterations == 256 {
                diagnostic_check_iterations = 0;
                let now = Instant::now();
                if (now - diagnostics_started).as_micros() >= DMA_DIAGNOSTICS_INTERVAL_US {
                    println!(
                        "DMA stats/5s: tx_late={} tx_errors={} tx_push_errors={} rx_errors={} rx_late={} dma_recoveries={} recovery_throttled={} midi={} cc={} midi_backlog_max={} midi_drain_max_us={} audio_batch_max_us={} patch_save_restarts={} late_after_restart={}",
                        tx_dma_late_count,
                        tx_dma_error_count,
                        tx_push_error_count,
                        rx_dma_error_count,
                        rx_dma_late_count,
                        dma_recovery_count,
                        dma_recovery_throttled_count,
                        midi_message_count,
                        midi_cc_count,
                        max_midi_backlog,
                        max_midi_drain_us,
                        max_audio_batch_us,
                        patch_save_dma_restarts,
                        late_after_patch_save_restart
                    );
                    diagnostics_started = now;
                    tx_dma_late_count = 0;
                    tx_dma_error_count = 0;
                    tx_push_error_count = 0;
                    rx_dma_error_count = 0;
                    rx_dma_late_count = 0;
                    dma_recovery_count = 0;
                    dma_recovery_throttled_count = 0;
                    midi_message_count = 0;
                    midi_cc_count = 0;
                    max_midi_backlog = 0;
                    max_midi_drain_us = 0;
                    max_audio_batch_us = 0;
                    patch_save_dma_restarts = 0;
                    late_after_patch_save_restart = 0;
                }
            }
        }
    }
}
