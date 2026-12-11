use super::*;

#[test]
fn fm_waveform_selection_edits_each_operator_and_persists_both() {
    use alloc::sync::Arc;
    use little_weirdo::synth::data::{
        patches::{BoxedPatch, BoxedPatches},
        waveforms::{BoxedWaveform, BoxedWaveforms},
    };

    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    patch.fm_config.enabled = true;
    patch.fm_config.carrier_waveform = 0;
    patch.fm_config.modulator_waveform = 1;
    let mut patches = BoxedPatches::new();
    patches.add(BoxedPatch::new(patch));
    let mut waveforms = BoxedWaveforms::new();
    for _ in 0..2 {
        waveforms.add(BoxedWaveform::new(include_bytes!(
            "../../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
        )));
    }
    let mut synth = Synth::new(44_100, 0, Arc::new(patches), Arc::new(waveforms));
    let mut selection = FmWaveformSelection::default();
    assert_eq!(selection.waveform(&synth.control().get_current_patch()), 0);
    selection.adjust(&mut synth, true);
    let patch = synth.control().get_current_patch();
    assert_eq!(
        (
            patch.fm_config.carrier_waveform,
            patch.fm_config.modulator_waveform
        ),
        (1, 1)
    );
    selection.toggle();
    assert_eq!(selection, FmWaveformSelection::Modulator);
    assert_eq!(selection.waveform(&patch), 1);
    selection.adjust(&mut synth, false);
    let saved = synth.control().get_current_patch();
    assert_eq!(
        (
            saved.fm_config.carrier_waveform,
            saved.fm_config.modulator_waveform
        ),
        (1, 0)
    );
    let mut buffer = [0; 1024];
    let restored: Patch =
        postcard::from_bytes(postcard::to_slice(&saved, &mut buffer).unwrap()).unwrap();
    assert!(synth.control().replace_stored_patch(0, restored));
    synth.load_patch(0);
    let loaded = synth.control().get_current_patch();
    assert_eq!(
        (
            loaded.fm_config.carrier_waveform,
            loaded.fm_config.modulator_waveform
        ),
        (1, 0)
    );
    selection.toggle();
    assert_eq!(selection, FmWaveformSelection::Carrier);
}

#[test]
fn fm_tuning_page_routes_extra_encoders_only_when_enabled() {
    use VoiceTuningAction::*;
    assert_eq!(
        VoicePage::Tuning.tuning_action(0, true, true),
        Some(Tune(1))
    );
    assert_eq!(
        VoicePage::Tuning.tuning_action(1, false, true),
        Some(Tune(2))
    );
    assert_eq!(
        VoicePage::Tuning.tuning_action(2, true, true),
        Some(FmRatio(true))
    );
    assert_eq!(
        VoicePage::Tuning.tuning_action(3, false, true),
        Some(FmDepth(false))
    );
    assert_eq!(VoicePage::Tuning.tuning_action(2, true, false), None);
    assert_eq!(VoicePage::Tuning.tuning_action(3, true, false), None);
    assert_eq!(VoicePage::Main.tuning_action(2, true, true), None);
}

#[test]
fn voice_pages_route_only_the_tuning_encoders() {
    let mut page = VoicePage::default();
    assert!(page.tuning_command(0, true).is_none());
    assert!(!page.handle_key_down(VOICE_PAGE_KEY_ID, false, false));
    assert!(!page.handle_key_down(VOICE_PAGE_KEY_ID, true, true));
    assert!(!page.handle_key_down(0, true, false));
    assert!(page.handle_key_down(VOICE_PAGE_KEY_ID, true, false));
    assert_eq!(page.tuning_command(0, false), Some(0));
    assert_eq!(page.tuning_command(0, true), Some(1));
    assert_eq!(page.tuning_command(1, false), Some(2));
    assert_eq!(page.tuning_command(1, true), Some(3));
    assert_eq!(page.tuning_command(2, true), None);
    assert_eq!(page.tuning_command(3, true), None);
    assert!(page.handle_key_down(VOICE_PAGE_KEY_ID, true, false));
    assert!(page.tuning_command(1, true).is_none());
}

#[test]
fn tuning_steps_saturate_and_signed_values_round_trip() {
    assert_eq!(step_tuning(i8::MIN, false), i8::MIN);
    assert_eq!(step_tuning(i8::MAX, true), i8::MAX);
    assert_eq!(step_tuning(-1, true), 0);
    for value in i8::MIN..=i8::MAX {
        assert_eq!(decode_tuning(encode_tuning(value)), Some(value));
    }
    assert_eq!(decode_tuning(256), None);
}

#[test]
fn selection_cycles_for_layered_modes_only_without_fm() {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    patch.synth_config.mode = SynthMode::QuadPoly;
    patch.fm_config.enabled = false;
    let mut selected = VoiceSelection::default();
    assert_eq!(selected.group(&patch), VoiceGroup::First);
    selected.toggle(&patch);
    assert_eq!(selected.group(&patch), VoiceGroup::Second);
    selected.toggle(&patch);
    assert_eq!(selected.group(&patch), VoiceGroup::First);

    patch.synth_config.mode = SynthMode::BiPoly;
    for expected in [
        VoiceGroup::BiFirst,
        VoiceGroup::BiSecond,
        VoiceGroup::BiThird,
        VoiceGroup::BiFourth,
    ] {
        assert_eq!(selected.group(&patch), expected);
        selected.toggle(&patch);
    }
    assert_eq!(selected.group(&patch), VoiceGroup::BiFirst);
    patch.fm_config.enabled = true;
    assert_eq!(selected.group(&patch), VoiceGroup::All);
    selected.toggle(&patch);
    patch.fm_config.enabled = false;
    assert_eq!(selected.group(&patch), VoiceGroup::BiFirst);

    patch.synth_config.mode = SynthMode::Mono;
    for expected in [
        VoiceGroup::MonoFirst,
        VoiceGroup::MonoSecond,
        VoiceGroup::MonoThird,
        VoiceGroup::MonoFourth,
        VoiceGroup::MonoFifth,
        VoiceGroup::MonoSixth,
        VoiceGroup::MonoSeventh,
        VoiceGroup::MonoEighth,
    ] {
        assert_eq!(selected.group(&patch), expected);
        selected.toggle(&patch);
    }
    assert_eq!(selected.group(&patch), VoiceGroup::MonoFirst);
    patch.fm_config.enabled = true;
    assert_eq!(selected.group(&patch), VoiceGroup::All);
    selected.toggle(&patch);
    patch.fm_config.enabled = false;
    assert_eq!(selected.group(&patch), VoiceGroup::MonoFirst);
    patch.synth_config.mode = SynthMode::OctoPoly;
    assert_eq!(selected.group(&patch), VoiceGroup::All);
    selected.toggle(&patch);
    patch.synth_config.mode = SynthMode::QuadPoly;
    patch.fm_config.enabled = true;
    assert_eq!(selected.group(&patch), VoiceGroup::All);
    selected.toggle(&patch);
    patch.fm_config.enabled = false;
    assert_eq!(selected.group(&patch), VoiceGroup::First);
}

#[test]
fn parameter_events_identify_their_group_and_parameter() {
    for group in [
        VoiceGroup::All,
        VoiceGroup::First,
        VoiceGroup::Second,
        VoiceGroup::BiFirst,
        VoiceGroup::BiSecond,
        VoiceGroup::BiThird,
        VoiceGroup::BiFourth,
        VoiceGroup::MonoFirst,
        VoiceGroup::MonoSecond,
        VoiceGroup::MonoThird,
        VoiceGroup::MonoFourth,
        VoiceGroup::MonoFifth,
        VoiceGroup::MonoSixth,
        VoiceGroup::MonoSeventh,
        VoiceGroup::MonoEighth,
    ] {
        for parameter in 0..4 {
            assert_eq!(
                decode_parameter_event(parameter_event_id(group, parameter)),
                Some((group, parameter))
            );
        }
    }
    assert_eq!(decode_parameter_event(4), None);
    assert_eq!(decode_parameter_event(64), None);
}

#[test]
fn envelope_midi_times_preserve_range_and_clamp_out_of_range_values() {
    assert_eq!(envelope_time_ms(0), 5);
    assert_eq!(envelope_time_ms(46), 135);
    assert_eq!(envelope_time_ms(127), 45_000);
    assert_eq!(envelope_time_ms(u8::MAX), 45_000);
    assert!((0..127).all(|value| envelope_time_ms(value) <= envelope_time_ms(value + 1)));
}

#[test]
fn envelope_commands_and_routed_patch_values() {
    for parameter in 0..4 {
        for clockwise in [false, true] {
            let command = EnvelopeCommand::Adjust {
                parameter,
                clockwise,
            };
            assert_eq!(EnvelopeCommand::from_value(command.value()), Some(command));
        }
    }
    assert_eq!(
        EnvelopeCommand::from_value(8),
        Some(EnvelopeCommand::Select)
    );
    assert_eq!(
        EnvelopeCommand::from_value(9),
        Some(EnvelopeCommand::Refresh)
    );
    assert_eq!(
        EnvelopeCommand::from_value(10),
        Some(EnvelopeCommand::CycleMode)
    );
    assert_eq!(EnvelopeCommand::CycleMode.value(), 10);
    assert_eq!(EnvelopeCommand::from_value(11), None);
    assert_eq!(step_envelope_value(0, 0, true), 2);
    assert_eq!(step_envelope_value(2, 0, false), 1);
    assert_eq!(step_envelope_value(127, 0, true), 127);
    assert_eq!(step_envelope_value(100, 2, true), 100);

    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    patch.fm_config.enabled = false;
    patch.routering_config.voices_to_envelop[1] = 3;
    patch.envelops[3].attack_time = envelope_time_ms(46);
    patch.envelops[3].sustain_level = 25;
    patch.reversed_envelopes = 1 << 3;
    patch.logarithmic_envelopes = 1 << 3;
    assert_eq!(
        routed_envelope_mode(&patch, VoiceGroup::Second),
        EnvelopeMode::ReverseLog
    );
    assert_eq!(
        routed_envelope_mode(&patch, VoiceGroup::First),
        EnvelopeMode::NormalLinear
    );
    let values = envelope_values(routed_envelope(&patch, VoiceGroup::Second));
    assert_eq!(values[0], 46);
    assert_eq!(values[2], 25);
    patch.fm_config.enabled = true;
    assert_eq!(
        routed_envelope_mode(&patch, VoiceGroup::All),
        EnvelopeMode::NormalLinear
    );
    patch.envelops[0].sustain_level = 62;
    assert_eq!(
        envelope_values(routed_envelope(&patch, VoiceGroup::All))[2],
        62
    );
}

#[test]
fn envelope_mode_display_values_round_trip_and_reject_invalid_values() {
    for mode in [
        EnvelopeMode::NormalLinear,
        EnvelopeMode::NormalLog,
        EnvelopeMode::ReverseLinear,
        EnvelopeMode::ReverseLog,
    ] {
        assert_eq!(EnvelopeMode::from_value(mode as u16), Some(mode));
    }
    assert_eq!(EnvelopeMode::from_value(4), None);
}
