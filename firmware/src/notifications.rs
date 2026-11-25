use esp_println::println;
use little_weirdo::{
    effects::filter::FilterSlope,
    synth::{
        Synth,
        control::VoiceGroup,
        noise::NoiseKind,
        router::RoutingConfiguration,
        waveform_oscillator::{WaveformLFOConfig, WaveformOscillatorConfig},
    },
};
use little_weirdo_gui::{Event, NAVIGATION_SIGNAL};

use crate::{
    encoder_highlights::EffectSwitch,
    mapping::{
        BITCRUNCH_CHANGED_EVENT_IDENTIFIER, DELAY_CHANGED_EVENT_IDENTIFIER,
        ENVELOPE_CHANGED_EVENT_IDENTIFIER, ENVELOPE_REVERSE_EVENT_ID,
        FILTER_CHANGED_EVENT_IDENTIFIER, FLANGER_CHANGED_EVENT_IDENTIFIER,
        FM_CHANGED_EVENT_IDENTIFIER, FM_WAVEFORM_SELECTION_EVENT_ID, LFO_CHANGED_EVENT_IDENTIFIER,
        MACHINE_MODE_CHANGED_EVENT_IDENTIFIER, MIX_CHANGED_EVENT_IDENTIFIER,
        OVERDRIVE_CHANGED_EVENT_IDENTIFIER, PATCH_SAVE_EVENT_IDENTIFIER,
        ROUTING_CHANGED_EVENT_IDENTIFIER, VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER,
        VOICE_TUNING_CHANGED_EVENT_IDENTIFIER, update_effect_switch, update_fm_enabled,
    },
};

pub(super) fn notify_envelope_parameters(synth: &mut Synth, group: VoiceGroup) {
    let patch = synth.control().get_current_patch();
    let values = crate::voice_selection::envelope_values(crate::voice_selection::routed_envelope(
        &patch, group,
    ));
    for (id, value) in values.into_iter().enumerate() {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                id: crate::voice_selection::parameter_event_id(group, id as u8),
                value: u16::from(value),
            })
            .is_err()
        {
            println!("envelope parameter display event dropped: queue full");
        }
    }
    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
            id: ENVELOPE_REVERSE_EVENT_ID,
            value: u16::from(crate::voice_selection::routed_envelope_reversed(
                &patch, group,
            )),
        })
        .is_err()
    {
        println!("envelope mode display event dropped: queue full");
    }
}

pub(super) fn notify_machine_mode(synth: &mut Synth) {
    let patch = synth.control().get_current_patch();
    update_fm_enabled(patch.fm_config.enabled);
    for (id, value) in [
        (0, patch.synth_config.mode as u16),
        (1, u16::from(patch.fm_config.enabled)),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: MACHINE_MODE_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("machine mode display event dropped: navigation queue full");
        }
    }
}

pub(super) fn notify_lfo_setting(config: WaveformLFOConfig, id: u8) {
    let value = match id {
        0 | 2 | 4 | 6 => config.soundbank_index as u16,
        1 | 3 | 5 | 7 => config.time,
        _ => return,
    };
    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: LFO_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("LFO display event dropped: navigation queue full");
    }
}

pub(super) fn notify_lfo_settings(synth: &mut Synth, pair: u8) {
    let lfos = synth.control().get_current_patch().lfos;
    for (id, config) in lfos.iter().enumerate().skip(pair as usize * 2).take(2) {
        notify_lfo_setting(*config, id as u8 * 2);
        notify_lfo_setting(*config, id as u8 * 2 + 1);
    }
}

fn send_routing_setting(routing: RoutingConfiguration, id: u8) {
    let value = match id {
        0 => (routing.lfo_to_filter as i16 + 1) as u16,
        1 => (routing.lfo_to_freq as i16 + 1) as u16,
        2 => routing.lfo_to_freq_amount,
        3 => (routing.lfo_to_balance as i16 + 1) as u16,
        _ => return,
    };
    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: ROUTING_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("routing display event dropped: navigation queue full");
    }
}

pub(super) fn notify_routing_setting(synth: &mut Synth, id: u8) {
    send_routing_setting(synth.control().get_current_patch().routering_config, id);
}

pub(super) fn notify_routing_settings(synth: &mut Synth) {
    let routing = synth.control().get_current_patch().routering_config;
    for id in 0..4 {
        send_routing_setting(routing, id);
    }
}

pub(super) fn notify_sync_effect_switches(synth: &mut Synth, filter_enabled: bool) {
    update_effect_switch(EffectSwitch::Filter, filter_enabled);
    update_effect_switch(
        EffectSwitch::Distortion,
        synth.control().overdrive_settings().0,
    );
    update_effect_switch(EffectSwitch::Delay, synth.control().delay_settings().0);
    update_effect_switch(EffectSwitch::Flanger, synth.control().flanger_settings().0);
    update_effect_switch(
        EffectSwitch::Bitcrunch,
        synth.control().bitcrunch_settings().0,
    );
}

pub(super) fn notify_filter_settings(synth: &mut Synth, enabled: bool, external_filter: bool) {
    let (_, cutoff, resonance, kind) = synth.control().filter_settings();
    update_effect_switch(EffectSwitch::Filter, enabled);
    let slope = match synth.control().filter_slope() {
        FilterSlope::Db12 => 0,
        FilterSlope::Db24 => 1,
    };
    let internal_enabled = synth.control().filter_config(false).enabled;
    let external_enabled = synth.control().filter_config(true).enabled;
    for (id, value) in [
        (5, external_filter as u16),
        (0, enabled as u16),
        (1, cutoff),
        (2, resonance),
        (3, kind as u16),
        (4, slope),
        (6, internal_enabled as u16),
        (8, external_enabled as u16),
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

pub(super) fn notify_filter_setting(
    synth: &mut Synth,
    id: u8,
    enabled: bool,
    external_filter: bool,
) {
    let (_, cutoff, resonance, kind) = synth.control().filter_settings();
    if id == 0 {
        update_effect_switch(EffectSwitch::Filter, enabled);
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
        5 => external_filter as u16,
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

pub(super) fn notify_overdrive_settings(synth: &mut Synth) {
    let (enabled, kind, threshold) = synth.control().overdrive_settings();
    update_effect_switch(EffectSwitch::Distortion, enabled);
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

pub(super) fn notify_overdrive_setting(synth: &mut Synth, id: u8) {
    let (enabled, kind, threshold) = synth.control().overdrive_settings();
    if id == 0 {
        update_effect_switch(EffectSwitch::Distortion, enabled);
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

pub(super) fn notify_delay_settings(synth: &mut Synth) {
    let (enabled, time, mix, feedback) = synth.control().delay_settings();
    update_effect_switch(EffectSwitch::Delay, enabled);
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

pub(super) fn notify_delay_setting(synth: &mut Synth, id: u8) {
    let (enabled, time, mix, feedback) = synth.control().delay_settings();
    if id == 0 {
        update_effect_switch(EffectSwitch::Delay, enabled);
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

pub(super) fn notify_flanger_settings(synth: &mut Synth) {
    let (enabled, base_delay, depth, rate, mix) = synth.control().flanger_settings();
    update_effect_switch(EffectSwitch::Flanger, enabled);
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

pub(super) fn notify_flanger_setting(synth: &mut Synth, id: u8) {
    let (enabled, base_delay, depth, rate, mix) = synth.control().flanger_settings();
    if id == 0 {
        update_effect_switch(EffectSwitch::Flanger, enabled);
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

pub(super) fn notify_bitcrunch_settings(synth: &mut Synth) {
    let (enabled, quantize_step, sample_hold_interval) = synth.control().bitcrunch_settings();
    update_effect_switch(EffectSwitch::Bitcrunch, enabled);
    for (id, value) in [
        (0, enabled as u16),
        (1, quantize_step),
        (2, sample_hold_interval as u16),
    ] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: BITCRUNCH_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .is_err()
        {
            println!("bitcrunch display event dropped: navigation queue full");
        }
    }
}

pub(super) fn notify_patch_save_result(patch_index: u16, succeeded: bool) {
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

pub(super) fn notify_fm_settings(synth: &mut Synth) {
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

pub(super) fn notify_fm_setting(synth: &mut Synth, id: u8) {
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

pub(super) fn notify_voice_parameters(
    synth: &mut Synth,
    group: VoiceGroup,
    fm_selection: crate::voice_selection::FmWaveformSelection,
) {
    let patch = synth.control().get_current_patch();
    if NAVIGATION_SIGNAL
        .try_send(Event {
            event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
            id: FM_WAVEFORM_SELECTION_EVENT_ID,
            value: fm_selection as u16,
        })
        .is_err()
    {
        println!("FM waveform selection display event dropped: navigation queue full");
    }
    let index = group.representative_index();
    let voice = patch.voices[index];
    let glide_time = if voice.glide { voice.glide_rate } else { 0 };
    let noise = match voice.noise {
        NoiseKind::None => 0,
        NoiseKind::White => 1,
        NoiseKind::Pink => 2,
        NoiseKind::Brown => 3,
    };
    let values = [
        (
            0,
            if patch.fm_config.enabled {
                fm_selection.waveform(&patch)
            } else {
                voice.soundbank_index
            },
        ),
        (1, glide_time),
        (2, noise),
        (3, patch.mixer_config.gain_voices[index]),
    ];

    for (id, value) in values {
        let id = crate::voice_selection::parameter_event_id(group, id);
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
    notify_voice_tuning(voice, group);
}

pub(super) fn notify_voice_tuning(voice: WaveformOscillatorConfig, group: VoiceGroup) {
    for (id, value) in [(0, voice.detune), (1, voice.freq_detune)] {
        if NAVIGATION_SIGNAL
            .try_send(Event {
                event_identifier: VOICE_TUNING_CHANGED_EVENT_IDENTIFIER,
                id: crate::voice_selection::parameter_event_id(group, id),
                value: crate::voice_selection::encode_tuning(value),
            })
            .is_err()
        {
            println!("voice tuning display event dropped: queue full");
        }
    }
}

pub(super) fn notify_mix_settings(synth: &mut Synth, pan: i8) {
    let patch = synth.control().get_current_patch();
    for (id, value) in [
        (1, patch.digital_gain),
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
