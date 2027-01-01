extern crate alloc;

use alloc::{sync::Arc, vec};

use core::sync::atomic::Ordering;
use embassy_futures::select::{Either, select};
use embassy_sync::channel::TrySendError;
use embassy_time::Timer;
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{
    dma_rx_stream_buffer, dma_tx_stream_buffer,
    i2s::master::{Channels, DataFormat, I2s, TdmConfig},
    peripherals::Peripherals,
    system::Cpu,
    time::{Instant, Rate},
};
use esp_println::println;
use little_weirdo::synth::noise::NoiseKind;
use little_weirdo::synth::{
    self, Synth,
    data::{
        patches::{BoxedPatch, BoxedPatches},
        waveforms::{BoxedWaveform, BoxedWaveforms},
    },
    patch::{Patch, SoundSource, SynthMode},
    sample_voice::{BoxedSample, BoxedSamples},
};

use little_weirdo_filesystem::WeirdoFileSystem;
use midi_msg::Channel;

use crate::notifications::{
    notify_bitcrunch_settings, notify_delay_setting, notify_delay_settings,
    notify_envelope_parameters, notify_filter_setting, notify_filter_settings,
    notify_flanger_setting, notify_flanger_settings, notify_fm_setting, notify_fm_settings,
    notify_lfo_setting, notify_lfo_settings, notify_machine_mode, notify_mix_settings,
    notify_overdrive_setting, notify_overdrive_settings, notify_patch_loaded,
    notify_patch_save_result, notify_routing_setting, notify_routing_settings,
    notify_sync_effect_switches, notify_voice_parameters, notify_voice_tuning,
};

use crate::{
    MIDI_MESSAGE_CHANNEL, PATCH_SAVE_DMA_PAUSE_CHANNEL, PATCH_SAVE_DMA_PAUSED_CHANNEL,
    PATCH_SAVE_DMA_RESUMED_CHANNEL, PATCH_SAVE_PARK_READY, PATCH_SAVE_REQUEST_CHANNEL,
    PATCH_SAVE_RESULT_CHANNEL, PATCH_SAVE_RESUME,
    codec_filter_updates::{codec_filter_configuration, signal_filter},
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
        ROUTING_AMOUNT_CONTROL, ROUTING_FILTER_AMOUNT_CONTROL, ROUTING_FILTER_CONTROL,
        ROUTING_FREQ_CONTROL, ROUTING_STATUS_CONTROL, VOICE_GAIN_CONTROL, VOICE_GLIDE_CONTROL,
        VOICE_NOISE_CONTROL, VOICE_SELECT_CONTROL, VOICE_STATUS_CONTROL, VOICE_TUNING_CONTROL,
        VOICE_WAVEFORM_CONTROL, envelope_time_ms,
    },
    sensor_control::pitch_offset,
    shared_flash::SharedFlash,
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

#[cfg(test)]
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

pub use crate::soundbank_layout::SoundBank;

pub struct PatchSaveRequest {
    pub patch_index: u16,
    pub patch: Patch,
}

pub struct PatchSaveResult {
    pub patch_index: u16,
    pub patch: Option<Patch>,
}

const BITCRUNCH_QUANTIZE_STEPS: [u16; 8] = [8, 16, 32, 64, 128, 256, 512, 1024];

/// Drum patches use the first slots of their bank, other sample patches one slot.
const DRUM_SAMPLE_SLOTS: u8 = 16;

#[derive(Debug)]
#[expect(dead_code, reason = "the patch error is only reported through Debug")]
enum SampleLoadError {
    Flash,
    Patch(little_weirdo::synth::patch::PatchError),
}

/// Bank/slot pairs that a patch source needs resident in memory.
fn sample_slots(source: SoundSource, sound_bank: &SoundBank) -> impl Iterator<Item = (u8, u8)> {
    let (bank, first, amount) = match source {
        SoundSource::Oscillators => (0, 0, 0),
        SoundSource::Samples(config) if config.is_drums => (
            config.sample_id / 100,
            config.sample_id % 100,
            DRUM_SAMPLE_SLOTS,
        ),
        SoundSource::Samples(config) => (config.sample_id / 100, config.sample_id % 100, 1),
    };
    let available = sound_bank
        .sample_counts
        .get(usize::from(bank))
        .copied()
        .unwrap_or(0);
    (first..first.saturating_add(amount).min(available)).map(move |slot| (bank, slot))
}

/// Reads only the samples a patch source plays from flash.
fn read_samples(
    filesystem: &mut WeirdoFileSystem<SharedFlash>,
    source: SoundSource,
    sound_bank: &SoundBank,
) -> Result<Arc<BoxedSamples>, SampleLoadError> {
    let mut samples = BoxedSamples::new();
    for (bank, slot) in sample_slots(source, sound_bank) {
        let key = crate::soundbank_layout::sample_key(bank, slot).ok_or(SampleLoadError::Flash)?;
        let length = filesystem
            .size_of_key_value(key)
            .map_err(|_| SampleLoadError::Flash)?;
        let mut sample = vec![0u8; length as usize];
        let read = filesystem
            .read_key_value(key, sample.as_mut_slice())
            .map_err(|_| SampleLoadError::Flash)?;
        if read != length {
            return Err(SampleLoadError::Flash);
        }
        samples.insert(bank * 100 + slot, BoxedSample::new(sample));
        crate::SOUNDBANK_SAMPLES_LOADED.fetch_add(1, Ordering::Relaxed);
    }
    Ok(Arc::new(samples))
}

/// Loads the samples a patch needs, then switches to it. The previous
/// sample set is replaced so only the active patch's samples stay in PSRAM.
fn switch_patch(
    synth: &mut Synth,
    filesystem: &mut WeirdoFileSystem<SharedFlash>,
    patches: &BoxedPatches,
    sound_bank: &SoundBank,
    program: u8,
) -> Result<(), SampleLoadError> {
    let source = patches
        .data
        .get(usize::from(program))
        .ok_or(SampleLoadError::Patch(
            little_weirdo::synth::patch::PatchError::UnknownPatch(program),
        ))?
        .data
        .source;
    if source != synth.control().source() || matches!(source, SoundSource::Samples(_)) {
        synth.set_samples(read_samples(filesystem, source, sound_bank)?);
    }
    crate::patch_load::load_patch(synth, program).map_err(SampleLoadError::Patch)
}

#[embassy_executor::task]
pub async fn synth_loop(storage: SharedFlash) {
    const SAMPLE_RATE: u32 = 44100;
    const AMOUNT_OF_SAMPLES_BUFFERING: usize = 1100;
    const BUFFER_SIZE: usize = 4 * AMOUNT_OF_SAMPLES_BUFFERING;
    const DMA_CHUNK_SIZE: usize = BUFFER_SIZE / 4;
    const DMA_RECOVERY_COOLDOWN_US: u64 = 100_000;
    const DMA_STALL_TIMEOUT_US: u64 = 100_000;

    esp_println::println!(
        "-:= > Starting Little Weirdo on core {}",
        Cpu::current() as usize
    );

    // I2S0, DMA_CH0, and GPIO38-42 are reserved for this loop.
    // SAFETY: main starts this loop once, and peripheral access follows the above.
    let peripherals = unsafe { Peripherals::steal() };

    let mut filesystem: WeirdoFileSystem<SharedFlash> = WeirdoFileSystem::new(
        storage,
        crate::soundbank_layout::SOUNDBANK_OFFSET,
        crate::soundbank_layout::SOUNDBANK_SIZE,
    )
    .expect("failed to initialize soundbank filesystem");

    let mut settings_buffer = vec![0u8; 512];
    let settings_len = filesystem
        .read_key_value(
            crate::soundbank_layout::SOUNDBANK_SETTINGS_KEY,
            &mut settings_buffer,
        )
        .expect("failed to read soundbank settings") as usize;
    let settings = settings_buffer
        .get(..settings_len)
        .expect("soundbank settings exceed read buffer");
    let sound_bank: SoundBank =
        postcard::from_bytes(settings).expect("failed to decode soundbank settings");
    assert!(
        sound_bank.is_valid(),
        "invalid or unsupported soundbank; rebuild and reflash"
    );
    println!("Soundbank Loaded = {}", sound_bank.name);

    let mut wt_on_heap = BoxedWaveforms::new();
    let mut wt_read_buffer = vec![0u8; 1200];
    for (bank, count) in sound_bank.waveform_counts.iter().copied().enumerate() {
        assert!(count <= 100, "invalid waveform bank size");
        for slot in 0..count {
            let key = crate::soundbank_layout::waveform_key(bank as u8, slot)
                .expect("valid waveform bank and slot");
            let size = filesystem
                .read_key_value(key, wt_read_buffer.as_mut_slice())
                .expect("failed to read waveform");
            assert_eq!(
                size as usize,
                wt_read_buffer.len(),
                "invalid waveform length"
            );
            assert!(wt_on_heap.insert(
                (bank as u16) * 100 + u16::from(slot),
                BoxedWaveform::new(&wt_read_buffer)
            ));
        }
    }
    let wt = Arc::new(wt_on_heap);

    let mut patches_on_heap = BoxedPatches::new();
    let mut patch_read_buffer = vec![0u8; 512];
    for pt in 0..sound_bank.amount_of_patches as u32 {
        let length_of_patch = filesystem
            .read_key_value(pt, &mut patch_read_buffer)
            .unwrap();
        let patch = Patch::from_postcard(&patch_read_buffer[..length_of_patch as usize]).unwrap();
        patches_on_heap.add(BoxedPatch::new(patch));
    }

    let patches = Arc::new(patches_on_heap);

    let initial_source = patches
        .data
        .first()
        .expect("soundbank has no patches")
        .data
        .source;
    crate::SOUNDBANK_SAMPLE_COUNT.store(
        sample_slots(initial_source, &sound_bank).count() as u32,
        core::sync::atomic::Ordering::Release,
    );
    let samples = read_samples(&mut filesystem, initial_source, &sound_bank)
        .expect("failed to read samples of the first patch");

    println!(
        "Soundbank: {} waveforms and {} samples available",
        sound_bank.amount_of_waveforms, sound_bank.amount_of_samples
    );

    let mut synth: synth::Synth = Synth::with_samples(
        SAMPLE_RATE as u16,
        0,
        Arc::clone(&patches),
        Arc::clone(&wt),
        samples,
    )
    .expect("failed to initialize synth with soundbank");
    synth.set_filter_cache_capacity(512).unwrap();
    crate::routing_control::disable_balance_routing(&mut synth);

    let initial_patch = synth.control().get_current_patch();
    crate::SOUNDBANK_READY.store(true, core::sync::atomic::Ordering::Release);
    crate::encoder_highlights::update_sample_source(initial_patch.source);
    let mut state = ControlChangeState {
        tilt_pitch_base_detune: core::array::from_fn(|index| initial_patch.voices[index].detune),
        filter_enabled: synth.control().filter_settings().0,
        external_filter: initial_patch.external_filter,
        tilt_pitch_offset: 0,
        mix_pan: initial_patch.mixer_config.balance,
        patch_save_index_high: 0,
        selected_voice: VoiceSelection::default(),
        fm_waveform_selection: FmWaveformSelection::default(),
        selected_envelope: VoiceSelection::default(),
    };
    notify_sync_effect_switches(&mut synth, state.filter_enabled);
    crate::encoder_highlights::update_fm_enabled(synth.control().fm_settings().0);
    notify_codec_filter_state(&mut synth);
    let mut last_lfo_codec_cutoff: Option<u16> = None;
    crate::GROUP_ENVELOPE_ENABLED.store(
        state.selected_envelope.group(&initial_patch)
            != little_weirdo::synth::control::VoiceGroup::All,
        core::sync::atomic::Ordering::Release,
    );
    notify_mix_settings(&mut synth, state.mix_pan);

    let rx_buffer = dma_rx_stream_buffer!(BUFFER_SIZE, DMA_CHUNK_SIZE);
    let tx_buffer = dma_tx_stream_buffer!(BUFFER_SIZE, DMA_CHUNK_SIZE);

    let dma_channel = peripherals.DMA_CH0;

    let mut i2s = I2s::new(
        peripherals.I2S0,
        dma_channel,
        TdmConfig::new_tdm_philips()
            .with_signal_loopback(true)
            .with_sample_rate(Rate::from_hz(44100))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::STEREO),
    )
    .unwrap()
    .into_async();

    i2s = i2s.with_mclk(peripherals.GPIO42);

    let i2s_tx = i2s
        .i2s_tx
        .with_bclk(peripherals.GPIO40)
        .with_ws(peripherals.GPIO41)
        .with_dout(peripherals.GPIO38)
        .build();

    let i2s_rx = i2s.i2s_rx.with_din(peripherals.GPIO39).build();

    esp_println::println!(
        "-:= > Starting LttL Weirdɵ DMA transfer with a {} ms buffer",
        (AMOUNT_OF_SAMPLES_BUFFERING * 1000 / SAMPLE_RATE as usize * 1000) / 1000
    );

    let mut buffer = vec![0u8; BUFFER_SIZE];
    let mut buffer_receiver = vec![0u8; BUFFER_SIZE + 4];
    let mut rx_pending = 0;
    let mut midi_message_receiver = MIDI_MESSAGE_CHANNEL.subscriber().unwrap();

    // Start DMA ONCE outside the loop
    let mut transfer = match i2s_tx.write(tx_buffer) {
        Ok(t) => t,
        Err((e, _, _)) => {
            println!("Failed to start TX DMA: {:?}", e);
            return;
        }
    };
    let mut rx_idle = Some((i2s_rx, rx_buffer));
    let mut receiver = None;
    let mut input_mode = crate::audio_input::InputMix::Off;
    let mut pending_rx_request = None;
    let mut rx_stop_barrier: Option<crate::audio_input::RxStopBarrier> = None;

    macro_rules! stop_rx {
        () => {
            if let Some(active) = receiver.take() {
                rx_idle = Some(active.stop());
            }
            synth.reset_input_gate();
            rx_pending = 0;
        };
    }

    macro_rules! start_rx {
        () => {{
            if receiver.is_some() {
                true
            } else {
                let (i2s_rx, rx_buffer) = rx_idle.take().expect("stopped RX retains its buffer");
                match i2s_rx.read(rx_buffer) {
                    Ok(active) => {
                        receiver = Some(active);
                        true
                    }
                    Err((error, i2s_rx, rx_buffer)) => {
                        println!("I2S RX DMA start failed: {:?}", error);
                        rx_idle = Some((i2s_rx, rx_buffer));
                        false
                    }
                }
            }
        }};
    }

    let mut pause_requested = false;
    let mut last_dma_recovery: Option<Instant> = None;
    let mut last_dma_progress = Instant::now();
    let mut pending_patch_notification = None;

    loop {
        while let Ok(command) = crate::noise_gate_control::GATE_COMMANDS.try_receive() {
            let mut config = synth.control().noise_gate_settings();
            crate::noise_gate_control::apply(&mut config, command);
            synth.control().set_noise_gate_settings(config);
            crate::noise_gate_control::publish_switches(config);
            if crate::synth_update_queue::SYNTH_UPDATES
                .try_send(crate::synth_update_queue::SynthNotification::Display(
                    little_weirdo_gui::Event {
                        event_identifier: crate::mapping::NOISE_GATE_CHANGED_EVENT_IDENTIFIER,
                        id: 0,
                        value: crate::noise_gate_control::encode(config),
                    },
                ))
                .is_err()
            {
                println!("noise gate display update dropped: queue full");
            }
        }
        if let Some(request) = pending_rx_request
            .take()
            .or_else(|| crate::audio_input::RX_REQUEST.try_take())
        {
            let enabled =
                request.mode.uses_rx() && crate::audio_input::RX_DESIRED.load(Ordering::Acquire);
            let success = if enabled && rx_stop_barrier.is_none() {
                start_rx!()
            } else {
                stop_rx!();
                if !request.mode.uses_rx() {
                    // Flush previously mixed samples from the TX ring before acknowledging.
                    rx_stop_barrier = Some(crate::audio_input::RxStopBarrier::new(
                        request.id,
                        BUFFER_SIZE,
                    ));
                    continue;
                }
                !request.mode.uses_rx()
            };
            if success && enabled {
                input_mode = request.mode;
            }
            if !success && enabled {
                crate::audio_input::RX_DESIRED.store(false, Ordering::Release);
            }
            crate::audio_input::RX_RESPONSE.signal(crate::audio_input::RxResponse {
                id: request.id,
                success,
            });
        }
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

        if pause_requested || PATCH_SAVE_DMA_PAUSE_CHANNEL.try_receive().is_ok() {
            pause_requested = false;
            // Stop both streams before the other core is parked for flash access.
            let (i2s_tx, tx_buffer) = transfer.stop();
            stop_rx!();
            println!("I2S DMA stopped for patch save");
            if PATCH_SAVE_DMA_PAUSED_CHANNEL.try_send(()).is_err() {
                println!("I2S DMA pause acknowledgement channel full");
            }
            // The core must hold no cross-core locks while it is parked for flash access.
            PATCH_SAVE_PARK_READY.store(true, Ordering::Release);
            while !PATCH_SAVE_RESUME.load(Ordering::Acquire) {
                Timer::after_millis(1).await;
            }
            PATCH_SAVE_PARK_READY.store(false, Ordering::Release);

            transfer = match i2s_tx.write(tx_buffer) {
                Ok(transfer) => transfer,
                Err((error, _, _)) => {
                    println!("I2S TX DMA restart failed after patch save: {:?}", error);
                    if PATCH_SAVE_DMA_RESUMED_CHANNEL.try_send(false).is_err() {
                        println!("I2S DMA restart status channel full");
                    }
                    return;
                }
            };
            if crate::audio_input::RX_DESIRED.load(Ordering::Acquire) && !start_rx!() {
                crate::audio_input::RX_DESIRED.store(false, Ordering::Release);
                crate::audio_input::RX_FAULT.signal(());
            }
            println!("I2S DMA restarted after patch save");
            last_dma_recovery = None;
            last_dma_progress = Instant::now();
            if PATCH_SAVE_DMA_RESUMED_CHANNEL.try_send(true).is_err() {
                println!("I2S DMA restart status channel full");
            }
        }

        let can_process_midi =
            crate::synth_update_queue::retry_pending(&mut pending_patch_notification);
        if can_process_midi && midi_message_receiver.available() > 0 {
            if let Some(event) = midi_message_receiver.try_next_message_pure() {
                let msg = event.message;
                if let midi_msg::MidiMsg::ChannelVoice { channel, msg } = msg {
                    match channel {
                        Channel::Ch2 | Channel::Ch1 => match msg {
                            midi_msg::ChannelVoiceMsg::ProgramChange { program } => {
                                if u16::from(program) >= sound_bank.amount_of_patches {
                                    println!(
                                        "program change rejected: patch {} is out of range",
                                        program
                                    );
                                    continue;
                                }

                                if let Err(error) = switch_patch(
                                    &mut synth,
                                    &mut filesystem,
                                    &patches,
                                    &sound_bank,
                                    program,
                                ) {
                                    println!(
                                        "program change rejected: patch {}: {:?}",
                                        program, error
                                    );
                                    continue;
                                }
                                state.tilt_pitch_offset = 0;
                                let patch = synth.control().get_current_patch();
                                crate::noise_gate_control::publish_switches(patch.noise_gate);
                                crate::encoder_highlights::update_sample_source(patch.source);
                                state.tilt_pitch_base_detune =
                                    core::array::from_fn(|index| patch.voices[index].detune);
                                state.filter_enabled = synth.control().filter_settings().0;
                                state.external_filter = patch.external_filter;
                                last_lfo_codec_cutoff = None;
                                state.selected_voice = VoiceSelection::default();
                                state.fm_waveform_selection = FmWaveformSelection::default();
                                state.selected_envelope = VoiceSelection::default();
                                crate::GROUP_ENVELOPE_ENABLED.store(
                                    state.selected_envelope.group(&patch)
                                        != little_weirdo::synth::control::VoiceGroup::All,
                                    core::sync::atomic::Ordering::Release,
                                );
                                state.mix_pan = patch.mixer_config.balance;
                                if let Err(TrySendError::Full(notification)) =
                                    notify_patch_loaded(patch, program, event.local)
                                {
                                    println!("patch notification queue full: deferring MIDI");
                                    pending_patch_notification = Some(notification);
                                }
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
                                        notify_mix_settings(&mut synth, state.mix_pan);
                                    }
                                    midi_msg::ControlChange::SoundControl1(value) => {
                                        let previous = synth.control().filter_settings().1;
                                        synth.control().change_cutoff(value);
                                        let cutoff = synth.control().filter_settings().1;
                                        if !event.local {
                                            notify_filter_setting(
                                                &mut synth,
                                                1,
                                                state.filter_enabled,
                                                state.external_filter,
                                            );
                                        }
                                        if state.external_filter {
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
                                        if !synth.control().change_voices_banked(
                                            little_weirdo::synth::control::VoiceGroup::All,
                                            value / 100,
                                            value % 100,
                                        ) {
                                            println!("waveform {} is unavailable", value);
                                        }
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
                                            state.selected_envelope.group(&patch),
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
                                            state.selected_envelope.group(&patch),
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
                                            state.selected_envelope.group(&patch),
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
                                            state.selected_envelope.group(&patch),
                                        );
                                    }
                                    midi_msg::ControlChange::CC { control, value } => {
                                        handle_control_change(
                                            &mut synth,
                                            &mut state,
                                            control,
                                            value,
                                            event.local,
                                            channel,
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
        // Drain RX independently so missing input cannot block synthesized output.
        if let Some(receiver) = receiver.as_mut() {
            let rx_avail = receiver.available_bytes();
            if rx_avail > buffer_receiver.len() - rx_pending {
                println!("I2S RX staging buffer full; dropping buffered input");
                rx_pending = 0;
            }
            if rx_avail > 0 {
                let popped = receiver.pop(&mut buffer_receiver[rx_pending..rx_pending + rx_avail]);
                rx_pending += popped;
                if popped != rx_avail {
                    println!("I2S RX DMA short read: {} of {}", popped, rx_avail);
                }
            }
        }
        let tx_avail = transfer.available_bytes();
        let frames_to_push = tx_avail.min(buffer.len()) / 4;

        if frames_to_push > 0 {
            let push_len = frames_to_push * 4;
            let input_frames = (rx_pending / 4).min(frames_to_push);
            for i in 0..frames_to_push {
                let base = i * 4;
                let input = if i < input_frames {
                    let rx_l =
                        i16::from_le_bytes([buffer_receiver[base], buffer_receiver[base + 1]]);
                    let rx_r =
                        i16::from_le_bytes([buffer_receiver[base + 2], buffer_receiver[base + 3]]);
                    [rx_l, rx_r]
                } else {
                    [0, 0]
                };
                let input = if i < input_frames {
                    synth.gate_input(input)
                } else {
                    input
                };
                let [out_l, out_r] =
                    crate::audio_input::render_sample(&mut synth, input_mode, input, state.mix_pan);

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

            let pushed = transfer.push(&buffer[..push_len]);
            if let Some(id) = rx_stop_barrier
                .as_mut()
                .and_then(|barrier| barrier.advance(pushed))
            {
                rx_stop_barrier = None;
                crate::audio_input::RX_RESPONSE
                    .signal(crate::audio_input::RxResponse { id, success: true });
            }
            if pushed > 0 {
                last_dma_progress = Instant::now();
            }
            if pushed != push_len {
                println!("I2S TX DMA short write: {} of {}", pushed, push_len);
            }
            let input_bytes = input_frames * 4;
            buffer_receiver.copy_within(input_bytes..rx_pending, 0);
            rx_pending -= input_bytes;
        } else {
            if can_process_midi && midi_message_receiver.available() > 0 {
                continue;
            }
            let elapsed = (Instant::now() - last_dma_progress).as_micros();
            let dma_result = match select(
                crate::audio_input::RX_REQUEST.wait(),
                select(
                    PATCH_SAVE_DMA_PAUSE_CHANNEL.receive(),
                    select(
                        Timer::after_micros(DMA_STALL_TIMEOUT_US.saturating_sub(elapsed)),
                        async {
                            if let Some(receiver) = receiver.as_mut() {
                                match select(
                                    receiver.wait_for_available_async(),
                                    transfer.wait_for_available_async(),
                                )
                                .await
                                {
                                    Either::First(result) => result.map_err(Either::First),
                                    Either::Second(result) => result.map_err(Either::Second),
                                }
                            } else {
                                transfer
                                    .wait_for_available_async()
                                    .await
                                    .map_err(Either::Second)
                            }
                        },
                    ),
                ),
            )
            .await
            {
                Either::First(request) => {
                    pending_rx_request = Some(request);
                    continue;
                }
                Either::Second(Either::First(())) => {
                    pause_requested = true;
                    continue;
                }
                Either::Second(Either::Second(Either::Second(Ok(())))) => false,
                Either::Second(Either::Second(Either::Second(Err(Either::First(error))))) => {
                    println!("I2S RX DMA error: {:?}; restarting RX", error);
                    stop_rx!();
                    if crate::audio_input::RX_DESIRED.load(Ordering::Acquire) && !start_rx!() {
                        crate::audio_input::RX_DESIRED.store(false, Ordering::Release);
                        crate::audio_input::RX_FAULT.signal(());
                    }
                    continue;
                }
                Either::Second(Either::Second(Either::Second(Err(Either::Second(error))))) => {
                    println!("I2S TX DMA error: {:?}", error);
                    true
                }
                Either::Second(Either::Second(Either::First(()))) => {
                    println!("I2S DMA stalled; restarting");
                    true
                }
            };

            if dma_result {
                if let Some(last_recovery) = last_dma_recovery {
                    let elapsed = (Instant::now() - last_recovery).as_micros();
                    if elapsed < DMA_RECOVERY_COOLDOWN_US {
                        if let Either::First(()) = select(
                            PATCH_SAVE_DMA_PAUSE_CHANNEL.receive(),
                            Timer::after_micros(DMA_RECOVERY_COOLDOWN_US - elapsed),
                        )
                        .await
                        {
                            pause_requested = true;
                            continue;
                        }
                    }
                }
                println!("I2S DMA restarting");
                let (i2s_tx, tx_buffer) = transfer.stop();
                stop_rx!();
                transfer = match i2s_tx.write(tx_buffer) {
                    Ok(transfer) => transfer,
                    Err((error, _, _)) => {
                        println!("I2S TX DMA recovery restart failed: {:?}", error);
                        return;
                    }
                };
                if crate::audio_input::RX_DESIRED.load(Ordering::Acquire) && !start_rx!() {
                    crate::audio_input::RX_DESIRED.store(false, Ordering::Release);
                    crate::audio_input::RX_FAULT.signal(());
                }
                last_dma_recovery = Some(Instant::now());
                last_dma_progress = Instant::now();
            }
        }
    }
}

struct ControlChangeState {
    tilt_pitch_base_detune: [i8; 8],
    filter_enabled: bool,
    external_filter: bool,
    tilt_pitch_offset: i8,
    mix_pan: i8,
    patch_save_index_high: u8,
    selected_voice: VoiceSelection,
    fm_waveform_selection: FmWaveformSelection,
    selected_envelope: VoiceSelection,
}

#[deny(unreachable_patterns)]
fn handle_control_change(
    synth: &mut Synth,
    state: &mut ControlChangeState,
    control: u8,
    value: u8,
    local: bool,
    channel: Channel,
) {
    match control {
        ENVELOPE_CONTROL if local => {
            let patch = synth.control().get_current_patch();
            match EnvelopeCommand::from_value(value) {
                Some(EnvelopeCommand::Adjust {
                    parameter,
                    clockwise,
                }) => {
                    let group = state.selected_envelope.group(&patch);
                    let current =
                        envelope_values(routed_envelope(&patch, group))[usize::from(parameter)];
                    let next = step_envelope_value(current, parameter, clockwise);
                    let time = envelope_time_ms(next);
                    synth.control().change_group_envelopes(
                        group,
                        (parameter == 0).then_some(time),
                        (parameter == 1).then_some(time),
                        (parameter == 2).then_some(i16::from(next)),
                        (parameter == 3).then_some(time),
                    );
                }
                Some(EnvelopeCommand::Select) => state.selected_envelope.toggle(&patch),
                Some(EnvelopeCommand::CycleMode) => {
                    let group = state.selected_envelope.group(&patch);
                    crate::voice_selection::cycle_envelope_mode(synth, group);
                }
                Some(EnvelopeCommand::Refresh) => {}
                None => {
                    println!("invalid envelope control value {}", value)
                }
            }
            let patch = synth.control().get_current_patch();
            notify_envelope_parameters(synth, state.selected_envelope.group(&patch));
        }
        MACHINE_MODE_CONTROL => {
            let mode = synth.control().get_current_patch().synth_config.mode;
            synth
                .control()
                .set_mode(step_machine_mode(mode, value != 0));
            state.selected_voice = VoiceSelection::default();
            state.fm_waveform_selection = FmWaveformSelection::default();
            state.selected_envelope = VoiceSelection::default();
            notify_machine_mode(synth);
            let patch = synth.control().get_current_patch();
            crate::GROUP_ENVELOPE_ENABLED.store(
                state.selected_envelope.group(&patch)
                    != little_weirdo::synth::control::VoiceGroup::All,
                core::sync::atomic::Ordering::Release,
            );
            notify_voice_parameters(
                synth,
                state.selected_voice.group(&patch),
                state.fm_waveform_selection,
            );
            notify_envelope_parameters(synth, state.selected_envelope.group(&patch));
        }
        MACHINE_MODE_STATUS_CONTROL => {
            notify_machine_mode(synth);
        }
        MACHINE_FM_TOGGLE_CONTROL if local => {
            if state.tilt_pitch_offset != 0 {
                apply_tilt_pitch_offset(synth, &state.tilt_pitch_base_detune, 0);
                state.tilt_pitch_offset = 0;
            }
            let enabled = synth.control().fm_settings().0;
            synth.control().set_fm_enabled(!enabled);
            state.selected_voice = VoiceSelection::default();
            state.fm_waveform_selection = FmWaveformSelection::default();
            state.selected_envelope = VoiceSelection::default();
            let patch = synth.control().get_current_patch();
            state.tilt_pitch_base_detune = core::array::from_fn(|index| patch.voices[index].detune);
            crate::GROUP_ENVELOPE_ENABLED.store(
                state.selected_envelope.group(&patch)
                    != little_weirdo::synth::control::VoiceGroup::All,
                core::sync::atomic::Ordering::Release,
            );
            notify_machine_mode(synth);
            notify_fm_settings(synth);
            notify_voice_parameters(
                synth,
                state.selected_voice.group(&patch),
                state.fm_waveform_selection,
            );
            notify_envelope_parameters(synth, state.selected_envelope.group(&patch));
        }
        control @ (LFO1_WAVEFORM_CONTROL
        | LFO1_TIME_CONTROL
        | LFO2_WAVEFORM_CONTROL
        | LFO2_TIME_CONTROL
        | LFO3_WAVEFORM_CONTROL
        | LFO3_TIME_CONTROL
        | LFO4_WAVEFORM_CONTROL
        | LFO4_TIME_CONTROL) => {
            let Some(id) = lfo_control_index(control) else {
                unreachable!("matched LFO control must have an index");
            };
            let lfo_index = id / 2;
            let patch = synth.control().get_current_patch();
            let mut config = patch.lfos[lfo_index as usize];
            let mut bank = patch.waveform_banks.lfos[lfo_index as usize];
            let previous = config;
            if id % 2 == 0 {
                let current = u16::from(bank) * 100 + u16::from(config.soundbank_index);
                if let Some(waveform) = synth.control().step_waveform(current, value != 0) {
                    bank = (waveform / 100) as u8;
                    config.soundbank_index = (waveform % 100) as u8;
                } else {
                    println!("LFO waveform selection unavailable: no waveforms");
                }
            } else {
                config.time = step_lfo_time(config.time, value != 0);
            }
            if bank != patch.waveform_banks.lfos[lfo_index as usize]
                || config.soundbank_index != previous.soundbank_index
                || config.time != previous.time
            {
                synth.control().change_lfo_banked(
                    lfo_index,
                    bank,
                    config.soundbank_index,
                    config.time,
                );
            }
            notify_lfo_setting(config, bank, id);
        }
        LFO_STATUS_CONTROL => {
            if value <= 1 {
                notify_lfo_settings(synth, value);
            } else {
                println!("invalid LFO menu pair {}", value);
            }
        }
        control @ (ROUTING_FILTER_CONTROL
        | ROUTING_FREQ_CONTROL
        | ROUTING_AMOUNT_CONTROL
        | ROUTING_FILTER_AMOUNT_CONTROL) => {
            let mut routing = synth.control().get_current_patch().routering_config;
            let clockwise = value != 0;
            let id = match control {
                ROUTING_FILTER_CONTROL => {
                    routing.lfo_to_filter = step_lfo_source(routing.lfo_to_filter, clockwise);
                    0
                }
                ROUTING_FREQ_CONTROL => {
                    routing.lfo_to_freq = step_lfo_source(routing.lfo_to_freq, clockwise);
                    1
                }
                ROUTING_AMOUNT_CONTROL => {
                    routing.lfo_to_freq_amount =
                        step_lfo_amount(routing.lfo_to_freq_amount, clockwise);
                    2
                }
                ROUTING_FILTER_AMOUNT_CONTROL => {
                    crate::routing_control::adjust_filter_amount(synth, clockwise);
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
            notify_routing_setting(synth, id);
        }
        ROUTING_STATUS_CONTROL => {
            notify_routing_settings(synth);
        }
        FILTER_ENABLE_CONTROL => {
            synth.control().toggle_filter();
            state.filter_enabled = synth.control().filter_settings().0;
            notify_filter_setting(synth, 0, state.filter_enabled, state.external_filter);
            if state.external_filter {
                notify_codec_filter_state(synth);
            }
        }
        FILTER_CUTOFF_CONTROL => {
            let previous = synth.control().filter_settings().1;
            crate::filter_control::adjust_cutoff(synth, value != 0, local);
            notify_filter_setting(synth, 1, state.filter_enabled, state.external_filter);
            if state.external_filter {
                notify_codec_filter_state(synth);
            }
            let cutoff = synth.control().filter_settings().1;
            if let Some(value) =
                crate::midi_output::PatchValue::changed_filter_cutoff(local, previous, cutoff)
            {
                crate::midi_output::send_patch_value(channel, value);
            }
        }
        crate::mapping::TILT_FILTER_CONTROL => {
            crate::filter_control::set_tilt_cutoff(synth, value);
            notify_filter_setting(synth, 1, state.filter_enabled, state.external_filter);
            if state.external_filter {
                notify_codec_filter_state(synth);
            }
        }
        crate::mapping::TILT_PITCH_CONTROL => {
            let next_offset = pitch_offset(value);
            if next_offset != state.tilt_pitch_offset {
                apply_tilt_pitch_offset(synth, &state.tilt_pitch_base_detune, next_offset);
                state.tilt_pitch_offset = next_offset;
            }
        }
        FILTER_RESONANCE_CONTROL => {
            synth.control().adjust_filter_resonance(value != 0);
            notify_filter_setting(synth, 2, state.filter_enabled, state.external_filter);
            if state.external_filter {
                notify_codec_filter_state(synth);
            }
        }
        FILTER_KIND_CONTROL => {
            synth.control().cycle_filter_kind(value != 0);
            notify_filter_setting(synth, 3, state.filter_enabled, state.external_filter);
            if state.external_filter {
                notify_codec_filter_state(synth);
            }
        }
        FILTER_SLOPE_CONTROL => {
            crate::filter_control::cycle_slope(synth);
            notify_filter_setting(synth, 4, state.filter_enabled, state.external_filter);
            if state.external_filter {
                notify_codec_filter_state(synth);
            }
        }
        FILTER_SOURCE_CONTROL => {
            state.external_filter = value != 0;
            synth.control().set_external_filter(state.external_filter);
            state.filter_enabled = synth.control().filter_settings().0;
            notify_filter_settings(synth, state.filter_enabled, state.external_filter);
        }
        FILTER_STATUS_CONTROL => {
            notify_filter_settings(synth, state.filter_enabled, state.external_filter);
        }
        OVERDRIVE_ENABLE_CONTROL => {
            synth.control().toggle_overdrive();
            notify_overdrive_setting(synth, 0);
        }
        OVERDRIVE_KIND_CONTROL => {
            synth.control().cycle_overdrive_kind(value != 0);
            notify_overdrive_setting(synth, 1);
        }
        OVERDRIVE_THRESHOLD_CONTROL => {
            synth.control().adjust_overdrive_threshold(value != 0);
            notify_overdrive_setting(synth, 2);
        }
        OVERDRIVE_STATUS_CONTROL => {
            notify_overdrive_settings(synth);
        }
        DELAY_ENABLE_CONTROL => {
            synth.control().toggle_delay();
            notify_delay_setting(synth, 0);
        }
        DELAY_TIME_CONTROL => {
            synth.control().adjust_delay_time(value != 0);
            notify_delay_setting(synth, 1);
        }
        DELAY_MIX_CONTROL => {
            synth.control().adjust_delay_mix(value != 0);
            notify_delay_setting(synth, 2);
        }
        DELAY_FEEDBACK_CONTROL => {
            synth.control().adjust_delay_feedback(value != 0);
            notify_delay_setting(synth, 3);
        }
        DELAY_STATUS_CONTROL => {
            notify_delay_settings(synth);
        }
        FLANGER_ENABLE_CONTROL => {
            synth.control().toggle_flanger();
            notify_flanger_setting(synth, 0);
        }
        FLANGER_BASE_DELAY_CONTROL => {
            synth.control().adjust_flanger_base_delay(value != 0);
            notify_flanger_setting(synth, 1);
        }
        FLANGER_DEPTH_CONTROL => {
            synth.control().adjust_flanger_depth(value != 0);
            notify_flanger_setting(synth, 2);
        }
        FLANGER_RATE_CONTROL => {
            synth.control().adjust_flanger_rate(value != 0);
            notify_flanger_setting(synth, 3);
        }
        FLANGER_MIX_CONTROL => {
            synth.control().adjust_flanger_mix(value != 0);
            notify_flanger_setting(synth, 4);
        }
        FLANGER_STATUS_CONTROL => {
            notify_flanger_settings(synth);
        }
        PATCH_SAVE_INDEX_HIGH_CONTROL => {
            state.patch_save_index_high = value & 1;
        }
        PATCH_SAVE_CONTROL => {
            let patch_index = ((state.patch_save_index_high as u16) << 7) | (value & 0x7F) as u16;
            let mut patch = synth.control().get_current_patch();
            if state.tilt_pitch_offset != 0 {
                for (index, voice) in patch.voices.iter_mut().enumerate() {
                    voice.detune = state.tilt_pitch_base_detune[index];
                }
            }
            let request = PatchSaveRequest { patch_index, patch };
            if PATCH_SAVE_REQUEST_CHANNEL.try_send(request).is_err() {
                println!("patch save request dropped: mapping queue full");
                notify_patch_save_result(patch_index, false);
            }
        }
        BITCRUNCH_ENABLE_CONTROL => {
            synth.control().toggle_bitcrunch();
            notify_bitcrunch_settings(synth);
        }
        BITCRUNCH_STATUS_CONTROL => {
            notify_bitcrunch_settings(synth);
        }
        BITCRUNCH_QUANTIZE_STEP_CONTROL => {
            let (_, current, _) = synth.control().bitcrunch_settings();
            synth
                .control()
                .set_bitcrunch_quantize_step(step_bitcrunch_quantize_step(current, value != 0));
            notify_bitcrunch_settings(synth);
        }
        BITCRUNCH_SAMPLE_HOLD_INTERVAL_CONTROL => {
            let (_, _, current) = synth.control().bitcrunch_settings();
            synth.control().set_bitcrunch_sample_hold_interval(
                step_bitcrunch_sample_hold_interval(current, value != 0),
            );
            notify_bitcrunch_settings(synth);
        }
        FM_CARRIER_WAVEFORM_CONTROL => {
            synth.control().adjust_fm_carrier_waveform(value != 0);
            notify_fm_setting(synth, 0);
            let patch = synth.control().get_current_patch();
            notify_voice_parameters(
                synth,
                state.selected_voice.group(&patch),
                state.fm_waveform_selection,
            );
        }
        FM_WAVEFORM_CONTROL => {
            synth.control().adjust_fm_modulator_waveform(value != 0);
            notify_fm_setting(synth, 1);
            let patch = synth.control().get_current_patch();
            notify_voice_parameters(
                synth,
                state.selected_voice.group(&patch),
                state.fm_waveform_selection,
            );
        }
        FM_RATIO_CONTROL => {
            synth.control().adjust_fm_modulator_ratio(value != 0);
            notify_fm_setting(synth, 2);
        }
        FM_DEPTH_CONTROL => {
            synth.control().adjust_fm_modulation_depth(value != 0);
            notify_fm_setting(synth, 3);
        }
        FM_STATUS_CONTROL => {
            notify_fm_settings(synth);
        }
        VOICE_WAVEFORM_CONTROL => {
            let patch = synth.control().get_current_patch();
            let group = state.selected_voice.group(&patch);
            if patch.fm_config.enabled {
                state.fm_waveform_selection.adjust(synth, value != 0);
                notify_fm_setting(synth, state.fm_waveform_selection as u8);
            } else {
                let index = group.representative_index();
                let current = u16::from(patch.waveform_banks.voices[index]) * 100
                    + u16::from(patch.voices[index].soundbank_index);
                if let Some(next) = synth.control().step_waveform(current, value != 0) {
                    synth.control().change_voices_banked(
                        group,
                        (next / 100) as u8,
                        (next % 100) as u8,
                    );
                } else {
                    println!("voice waveform selection unavailable: no waveforms");
                }
            }
            notify_voice_parameters(synth, group, state.fm_waveform_selection);
        }
        VOICE_GLIDE_CONTROL => {
            let patch = synth.control().get_current_patch();
            let group = state.selected_voice.group(&patch);
            let voice = patch.voices[group.representative_index()];
            let current = if voice.glide { voice.glide_rate } else { 0 };
            let next = if value != 0 {
                current.saturating_add(1).min(127)
            } else {
                current.saturating_sub(1)
            };
            synth.control().set_voices_glide_enabled(group, next != 0);
            if next != 0 {
                synth.control().set_voices_glide_time(group, next);
            }
            notify_voice_parameters(synth, group, state.fm_waveform_selection);
        }
        VOICE_NOISE_CONTROL => {
            let patch = synth.control().get_current_patch();
            let group = state.selected_voice.group(&patch);
            let current = patch.voices[group.representative_index()].noise;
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
            notify_voice_parameters(synth, group, state.fm_waveform_selection);
        }
        VOICE_GAIN_CONTROL => {
            let patch = synth.control().get_current_patch();
            let group = state.selected_voice.group(&patch);
            let current = patch.mixer_config.gain_voices[group.representative_index()];
            let next = if value != 0 {
                current.saturating_add(1).min(100)
            } else {
                current.saturating_sub(1)
            };
            synth.control().change_voices_volume(group, next);
            notify_voice_parameters(synth, group, state.fm_waveform_selection);
        }
        VOICE_TUNING_CONTROL if local => {
            if value > 3 {
                println!("invalid voice tuning command {}", value);
                return;
            }
            if state.tilt_pitch_offset != 0 {
                apply_tilt_pitch_offset(synth, &state.tilt_pitch_base_detune, 0);
                state.tilt_pitch_offset = 0;
            }
            let patch = synth.control().get_current_patch();
            let group = state.selected_voice.group(&patch);
            let voice = patch.voices[group.representative_index()];
            if value < 2 {
                synth
                    .control()
                    .set_voices_detune(group, step_tuning(voice.detune, value % 2 != 0));
            } else {
                synth
                    .control()
                    .set_voices_freq_detune(group, step_tuning(voice.freq_detune, value % 2 != 0));
            }
            let patch = synth.control().get_current_patch();
            state.tilt_pitch_base_detune = core::array::from_fn(|index| patch.voices[index].detune);
            notify_voice_tuning(patch.voices[group.representative_index()], group);
        }
        MIX_GAIN_CONTROL => {
            crate::mix_control::adjust_digital_gain(synth, value != 0);
            notify_mix_settings(synth, state.mix_pan);
        }
        MIX_PAN_CONTROL => {
            state.mix_pan = if value != 0 {
                state.mix_pan.saturating_add(1).min(100)
            } else {
                state.mix_pan.saturating_sub(1).max(-100)
            };
            notify_mix_settings(synth, state.mix_pan);
        }
        MIX_REFRESH_CONTROL => {
            notify_mix_settings(synth, state.mix_pan);
        }
        VOICE_STATUS_CONTROL => {
            let patch = synth.control().get_current_patch();
            notify_voice_parameters(
                synth,
                state.selected_voice.group(&patch),
                state.fm_waveform_selection,
            );
        }
        VOICE_SELECT_CONTROL if local => {
            let patch = synth.control().get_current_patch();
            if patch.fm_config.enabled {
                state.fm_waveform_selection.toggle();
            } else {
                state.selected_voice.toggle(&patch);
            }
            notify_voice_parameters(
                synth,
                state.selected_voice.group(&patch),
                state.fm_waveform_selection,
            );
        }
        _ => {}
    }
}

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
    signal_filter(codec_filter_configuration(config, cutoff));
}
