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
use little_weirdo::{
    effects::filter::FilterSlope,
    math,
    synth::{
        self, Synth,
        data::{
            patches::{BoxedPatch, BoxedPatches},
            waveforms::{BoxedWaveform, BoxedWaveforms},
        },
        patch::Patch,
    },
    wavetable::{
        data::patches::BoxedSamplerPatches,
        sample_voice::{BoxedSample, BoxedSamples},
    },
};

use little_weirdo::synth::noise::NoiseKind;
use little_weirdo_filesystem::WeirdoFileSystem;
use little_weirdo_gui::{Event, NAVIGATION_SIGNAL};
use midi_msg::Channel;
use serde::Deserialize;
use serde::Serialize;
use smart_leds::colors;

use crate::{
    MIDI_MESSAGE_CHANNEL, MIX_INPUT, PATCH_SAVE_DMA_PAUSE_CHANNEL, PATCH_SAVE_DMA_PAUSED_CHANNEL,
    PATCH_SAVE_DMA_RESUME_CHANNEL, PATCH_SAVE_DMA_RESUMED_CHANNEL, PATCH_SAVE_REQUEST_CHANNEL,
    PATCH_SAVE_RESULT_CHANNEL,
    led::{LED_MESSAGE_CHANNEL, LedMessage},
    mapping::{
        BITCRUNCH_CHANGED_EVENT_IDENTIFIER, BITCRUNCH_ENABLE_CONTROL, BITCRUNCH_STATUS_CONTROL,
        DELAY_CHANGED_EVENT_IDENTIFIER, DELAY_ENABLE_CONTROL, DELAY_FEEDBACK_CONTROL,
        DELAY_MIX_CONTROL, DELAY_STATUS_CONTROL, DELAY_TIME_CONTROL,
        FILTER_CHANGED_EVENT_IDENTIFIER, FILTER_CUTOFF_CONTROL, FILTER_ENABLE_CONTROL,
        FILTER_KIND_CONTROL, FILTER_RESONANCE_CONTROL, FILTER_SLOPE_CONTROL, FILTER_STATUS_CONTROL,
        FLANGER_BASE_DELAY_CONTROL, FLANGER_CHANGED_EVENT_IDENTIFIER, FLANGER_DEPTH_CONTROL,
        FLANGER_ENABLE_CONTROL, FLANGER_MIX_CONTROL, FLANGER_RATE_CONTROL, FLANGER_STATUS_CONTROL,
        FM_CARRIER_WAVEFORM_CONTROL, FM_CHANGED_EVENT_IDENTIFIER, FM_DEPTH_CONTROL, FM_KEY_LED_ID,
        FM_RATIO_CONTROL, FM_STATUS_CONTROL, FM_WAVEFORM_CONTROL, MIX_CHANGED_EVENT_IDENTIFIER,
        MIX_GAIN_CONTROL, MIX_PAN_CONTROL, MIX_REFRESH_CONTROL, OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
        OVERDRIVE_ENABLE_CONTROL, OVERDRIVE_KIND_CONTROL, OVERDRIVE_STATUS_CONTROL,
        OVERDRIVE_THRESHOLD_CONTROL, PATCH_SAVE_CONTROL, PATCH_SAVE_EVENT_IDENTIFIER,
        PATCH_SAVE_INDEX_HIGH_CONTROL, VOICE_GAIN_CONTROL, VOICE_GLIDE_CONTROL,
        VOICE_NOISE_CONTROL, VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER, VOICE_STATUS_CONTROL,
        VOICE_WAVEFORM_CONTROL, envelope_time_ms,
    },
};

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

fn notify_key1_led(enabled: bool) {
    if LED_MESSAGE_CHANNEL
        .try_send(LedMessage {
            color: if enabled { colors::GREEN } else { colors::RED },
            id: FM_KEY_LED_ID,
        })
        .is_err()
    {
        println!("key 1 LED update dropped: LED queue full");
    }
}

fn notify_filter_settings(synth: &mut Synth) {
    let (enabled, cutoff, resonance, kind) = synth.control().filter_settings();
    notify_key1_led(enabled);
    let slope = match synth.control().filter_slope() {
        FilterSlope::Db12 => 0,
        FilterSlope::Db24 => 1,
    };
    for (id, value) in [
        (0, enabled as u16),
        (1, cutoff),
        (2, resonance),
        (3, kind as u16),
        (4, slope),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: FILTER_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("filter display event dropped: navigation queue full");
        }
    }
}

fn notify_filter_setting(synth: &mut Synth, id: u8) {
    let (enabled, cutoff, resonance, kind) = synth.control().filter_settings();
    if id == 0 {
        notify_key1_led(enabled);
    }
    let value = match id {
        0 => enabled as u16,
        1 => cutoff,
        2 => resonance,
        3 => kind as u16,
        4 => match synth.control().filter_slope() {
            FilterSlope::Db12 => 0,
            FilterSlope::Db24 => 1,
        },
        _ => return,
    };

    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: FILTER_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("filter display event dropped: navigation queue full");
    }
}

fn notify_overdrive_settings(synth: &mut Synth) {
    let (enabled, kind, threshold) = synth.control().overdrive_settings();
    notify_key1_led(enabled);
    for (id, value) in [(0, enabled as u16), (1, kind as u16), (2, threshold)] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("overdrive display event dropped: navigation queue full");
        }
    }
}

fn notify_overdrive_setting(synth: &mut Synth, id: u8) {
    let (enabled, kind, threshold) = synth.control().overdrive_settings();
    if id == 0 {
        notify_key1_led(enabled);
    }
    let value = match id {
        0 => enabled as u16,
        1 => kind as u16,
        2 => threshold,
        _ => return,
    };

    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("overdrive display event dropped: navigation queue full");
    }
}

fn notify_delay_settings(synth: &mut Synth) {
    let (enabled, time, mix, feedback) = synth.control().delay_settings();
    notify_key1_led(enabled);
    for (id, value) in [
        (0, enabled as u16),
        (1, time),
        (2, mix as u16),
        (3, feedback as u16),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("delay display event dropped: navigation queue full");
        }
    }
}

fn notify_delay_setting(synth: &mut Synth, id: u8) {
    let (enabled, time, mix, feedback) = synth.control().delay_settings();
    if id == 0 {
        notify_key1_led(enabled);
    }
    let value = match id {
        0 => enabled as u16,
        1 => time,
        2 => mix as u16,
        3 => feedback as u16,
        _ => return,
    };

    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("delay display event dropped: navigation queue full");
    }
}

fn notify_flanger_settings(synth: &mut Synth) {
    let (enabled, base_delay, depth, rate, mix) = synth.control().flanger_settings();
    notify_key1_led(enabled);
    for (id, value) in [
        (0, enabled as u16),
        (1, base_delay),
        (2, depth),
        (3, rate),
        (4, mix as u16),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: FLANGER_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("flanger display event dropped: navigation queue full");
        }
    }
}

fn notify_flanger_setting(synth: &mut Synth, id: u8) {
    let (enabled, base_delay, depth, rate, mix) = synth.control().flanger_settings();
    if id == 0 {
        notify_key1_led(enabled);
    }
    let value = match id {
        0 => enabled as u16,
        1 => base_delay,
        2 => depth,
        3 => rate,
        4 => mix as u16,
        _ => return,
    };

    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: FLANGER_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("flanger display event dropped: navigation queue full");
    }
}

fn notify_bitcrunch_setting(synth: &mut Synth) {
    let enabled = synth.control().bitcrunch_enabled();
    notify_key1_led(enabled);
    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: BITCRUNCH_CHANGED_EVENT_IDENTIFIER,
            id: 0,
            value: enabled as u16,
        })
        .is_err()
    {
        println!("bitcrunch display event dropped: navigation queue full");
    }
}

fn notify_patch_save_result(patch_index: u16, succeeded: bool) {
    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: PATCH_SAVE_EVENT_IDENTIFIER,
            id: patch_index as u8,
            value: succeeded as u16,
        })
        .is_err()
    {
        println!("patch save display event dropped: navigation queue full");
    }
}

fn notify_fm_settings(synth: &mut Synth) {
    let (_, waveform, ratio, depth) = synth.control().fm_settings();
    for (id, value) in [
        (0, synth.control().fm_carrier_waveform() as u16),
        (1, waveform as u16),
        (2, ratio as u16),
        (3, depth),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("FM display event dropped: navigation queue full");
        }
    }
}

fn notify_fm_setting(synth: &mut Synth, id: u8) {
    let (_, waveform, ratio, depth) = synth.control().fm_settings();
    let value = match id {
        0 => synth.control().fm_carrier_waveform() as u16,
        1 => waveform as u16,
        2 => ratio as u16,
        3 => depth,
        _ => return,
    };

    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("FM display event dropped: navigation queue full");
    }
}

fn notify_voice_parameters(synth: &mut Synth) {
    let patch = synth.control().get_current_patch();
    let voice = patch.voices[0];
    let glide_time = if voice.glide { voice.glide_rate } else { 0 };
    let noise = match voice.noise {
        NoiseKind::None => 0,
        NoiseKind::White => 1,
        NoiseKind::Pink => 2,
        NoiseKind::Brown => 3,
    };
    let values = [
        (0, voice.soundbank_index),
        (1, glide_time),
        (2, noise),
        (3, patch.mixer_config.gain_voices[0]),
    ];

    for (id, value) in values {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER,
                id,
                value: value as u16,
            })
            .is_err()
        {
            println!("voice parameter display event dropped: queue full");
        }
    }
}

fn notify_mix_settings(synth: &mut Synth, pan: i8) {
    let patch = synth.control().get_current_patch();
    for (id, value) in [
        (1, patch.mixer_config.gain_main.min(100) as u16),
        (3, pan as i16 as u16),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: MIX_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("mix display event dropped: navigation queue full");
        }
    }
}

fn apply_mix_pan(left: i16, right: i16, pan: i8) -> [i16; 2] {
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
        let patch: Patch =
            postcard::from_bytes(&patch_read_buffer[..length_of_patch as usize]).unwrap();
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
    let initial_patch = synth.control().get_current_patch();
    let mut mix_pan = initial_patch.mixer_config.balance;
    let mut patch_save_index_high = 0u8;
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
            if let Some(msg) = midi_message_receiver.try_next_message_pure() {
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
                                mix_pan = synth.control().get_current_patch().mixer_config.balance;
                                notify_mix_settings(&mut synth, mix_pan);
                            }
                            midi_msg::ChannelVoiceMsg::NoteOn { note, velocity } => {
                                synth.note_on(note, velocity);
                            }
                            midi_msg::ChannelVoiceMsg::NoteOff { note, .. } => {
                                synth.note_off(note);
                            }
                            midi_msg::ChannelVoiceMsg::ControlChange { control } => match control {
                                midi_msg::ControlChange::Volume(volume) => {
                                    synth.control().change_main_volume(volume as u8);
                                    notify_mix_settings(&mut synth, mix_pan);
                                }
                                midi_msg::ControlChange::SoundControl1(value) => {
                                    synth.control().change_cutoff(value);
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
                                }
                                midi_msg::ControlChange::DecayTime(value) => {
                                    synth.control().change_all_envelopes(
                                        None,
                                        Some(envelope_time_ms(value)),
                                        None,
                                        None,
                                    );
                                }
                                midi_msg::ControlChange::SoundControl3(value) => {
                                    synth.control().change_all_envelopes(
                                        None,
                                        None,
                                        Some(value.min(100) as i16),
                                        None,
                                    );
                                }
                                midi_msg::ControlChange::ReleaseTime(value) => {
                                    synth.control().change_all_envelopes(
                                        None,
                                        None,
                                        None,
                                        Some(envelope_time_ms(value)),
                                    );
                                }
                                midi_msg::ControlChange::CC { control, .. }
                                    if control == FILTER_ENABLE_CONTROL =>
                                {
                                    synth.control().toggle_filter();
                                    notify_filter_setting(&mut synth, 0);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == FILTER_CUTOFF_CONTROL =>
                                {
                                    synth.control().adjust_filter_cutoff(value != 0);
                                    notify_filter_setting(&mut synth, 1);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == FILTER_RESONANCE_CONTROL =>
                                {
                                    synth.control().adjust_filter_resonance(value != 0);
                                    notify_filter_setting(&mut synth, 2);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == FILTER_KIND_CONTROL =>
                                {
                                    synth.control().cycle_filter_kind(value != 0);
                                    notify_filter_setting(&mut synth, 3);
                                }
                                midi_msg::ControlChange::CC { control, .. }
                                    if control == FILTER_SLOPE_CONTROL =>
                                {
                                    synth.control().cycle_filter_slope();
                                    notify_filter_setting(&mut synth, 4);
                                }
                                midi_msg::ControlChange::CC { control, .. }
                                    if control == FILTER_STATUS_CONTROL =>
                                {
                                    notify_filter_settings(&mut synth);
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
                                    let request = PatchSaveRequest {
                                        patch_index,
                                        patch: synth.control().get_current_patch(),
                                    };
                                    if PATCH_SAVE_REQUEST_CHANNEL.try_send(request).is_err() {
                                        println!("patch save request dropped: mapping queue full");
                                        notify_patch_save_result(patch_index, false);
                                    }
                                }
                                midi_msg::ControlChange::CC { control, .. }
                                    if control == BITCRUNCH_ENABLE_CONTROL =>
                                {
                                    synth.control().toggle_bitcrunch();
                                    notify_bitcrunch_setting(&mut synth);
                                }
                                midi_msg::ControlChange::CC { control, .. }
                                    if control == BITCRUNCH_STATUS_CONTROL =>
                                {
                                    notify_bitcrunch_setting(&mut synth);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == FM_CARRIER_WAVEFORM_CONTROL =>
                                {
                                    synth.control().adjust_fm_carrier_waveform(value != 0);
                                    notify_fm_setting(&mut synth, 0);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == FM_WAVEFORM_CONTROL =>
                                {
                                    synth.control().adjust_fm_modulator_waveform(value != 0);
                                    notify_fm_setting(&mut synth, 1);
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
                                    let waveform_count = (sound_bank.amount_of_waveforms as usize)
                                        .min(u8::MAX as usize + 1);
                                    if waveform_count > 0 {
                                        let current = synth.control().get_current_patch().voices[0]
                                            .soundbank_index
                                            as usize
                                            % waveform_count;
                                        let next = if value != 0 {
                                            (current + 1) % waveform_count
                                        } else {
                                            (current + waveform_count - 1) % waveform_count
                                        };
                                        synth.control().change_all_voices(next as u8);
                                    }
                                    notify_voice_parameters(&mut synth);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == VOICE_GLIDE_CONTROL =>
                                {
                                    let voice = synth.control().get_current_patch().voices[0];
                                    let current = if voice.glide { voice.glide_rate } else { 0 };
                                    let next = if value != 0 {
                                        current.saturating_add(1).min(127)
                                    } else {
                                        current.saturating_sub(1)
                                    };
                                    synth.control().set_glide_enabled(next != 0);
                                    if next != 0 {
                                        synth.control().set_glide_time(next);
                                    }
                                    notify_voice_parameters(&mut synth);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == VOICE_NOISE_CONTROL =>
                                {
                                    let current = synth.control().get_current_patch().voices[0].noise;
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
                                    synth.control().change_all_voices_noise(next);
                                    notify_voice_parameters(&mut synth);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == VOICE_GAIN_CONTROL =>
                                {
                                    let current = synth
                                        .control()
                                        .get_current_patch()
                                        .mixer_config
                                        .gain_voices[0];
                                    let next = if value != 0 {
                                        current.saturating_add(1).min(100)
                                    } else {
                                        current.saturating_sub(1)
                                    };
                                    synth.control().change_all_voices_volume(next);
                                    notify_voice_parameters(&mut synth);
                                }
                                midi_msg::ControlChange::CC { control, value }
                                    if control == MIX_GAIN_CONTROL =>
                                {
                                    let current = synth
                                        .control()
                                        .get_current_patch()
                                        .mixer_config
                                        .gain_main
                                        .min(100);
                                    let next = if value != 0 {
                                        current.saturating_add(1).min(100)
                                    } else {
                                        current.saturating_sub(1)
                                    };
                                    synth.control().change_main_volume(next);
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
                                    notify_voice_parameters(&mut synth);
                                }
                                _ => {}
                            },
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
        if rx_dma_error.is_none() && tx_dma_error.is_none() && tx_frames > 0 && rx_frames_total > 0 {
            let frames_to_push = tx_frames.min(rx_frames_total);
            let push_len = frames_to_push * 4;
            let audio_batch_started = DMA_STATS_ENABLED.then(Instant::now);

            // Direct slice copy avoids manual index math & endianness bugs
            //  buffer[..push_len].copy_from_slice(&buffer_receiver[..push_len]);
            for i in 0..frames_to_push {
                let base = i * 4;
                let [s_l, s_r] = synth.clock_and_output();
                let [s_l, s_r] = apply_mix_pan(s_l, s_r, mix_pan);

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
