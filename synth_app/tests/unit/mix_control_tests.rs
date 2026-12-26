use super::*;
use alloc::sync::Arc;
use little_weirdo::synth::{
    data::{
        patches::{BoxedPatch, BoxedPatches},
        waveforms::{BoxedWaveform, BoxedWaveforms},
    },
    patch::Patch,
};

fn test_synth() -> Synth {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    for voice in &mut patch.voices {
        voice.soundbank_index = 0;
    }
    for lfo in &mut patch.lfos {
        lfo.soundbank_index = 0;
    }
    let mut patches = BoxedPatches::new();
    patches.add(BoxedPatch::new(patch));
    let mut waveforms = BoxedWaveforms::new();
    waveforms.add(BoxedWaveform::new(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
    )));
    Synth::new(44_100, 0, Arc::new(patches), Arc::new(waveforms))
}

#[test]
fn encoder_changes_digital_gain_without_changing_main_gain() {
    let mut synth = test_synth();
    synth.control().set_digital_gain(100);
    let main_gain = synth.control().get_current_patch().mixer_config.gain_main;
    adjust_digital_gain(&mut synth, true);
    assert_eq!(synth.control().get_current_patch().digital_gain, 101);
    adjust_digital_gain(&mut synth, false);
    let patch = synth.control().get_current_patch();
    assert_eq!(patch.digital_gain, 100);
    assert_eq!(patch.mixer_config.gain_main, main_gain);

    synth.control().set_digital_gain(0);
    adjust_digital_gain(&mut synth, false);
    assert_eq!(synth.control().get_current_patch().digital_gain, 0);
    synth.control().set_digital_gain(299);
    adjust_digital_gain(&mut synth, true);
    assert_eq!(synth.control().get_current_patch().digital_gain, 300);
    adjust_digital_gain(&mut synth, true);
    assert_eq!(synth.control().get_current_patch().digital_gain, 300);
    synth.control().set_digital_gain(u16::MAX);
    adjust_digital_gain(&mut synth, false);
    assert_eq!(synth.control().get_current_patch().digital_gain, 299);
}

#[test]
fn adjusted_gain_survives_postcard_save_and_patch_reload() {
    let mut synth = test_synth();
    synth.control().set_digital_gain(199);
    adjust_digital_gain(&mut synth, true);
    let patch = synth.control().get_current_patch();
    let mut buffer = [0; 512];
    let bytes = postcard::to_slice(&patch, &mut buffer).unwrap();
    let restored = Patch::from_postcard(bytes).unwrap();
    assert_eq!(restored.digital_gain, 200);
    assert_eq!(
        restored.mixer_config.gain_main,
        patch.mixer_config.gain_main
    );
    assert!(synth.control().replace_stored_patch(0, restored));
    synth.control().set_digital_gain(0);
    synth.load_patch(0);
    assert_eq!(synth.control().get_current_patch().digital_gain, 200);
}

#[test]
fn existing_soundbank_patches_default_to_unity_gain() {
    for bytes in [
        include_bytes!("../../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp")
            .as_slice(),
        include_bytes!("../../../soundbank/data/squeaky_weirdo/patches/bank0/fm.lwp").as_slice(),
    ] {
        assert_eq!(Patch::from_postcard(bytes).unwrap().digital_gain, 100);
    }
}

#[test]
fn envelope_modes_follow_groups_and_survive_patch_reload() {
    use little_weirdo::synth::control::VoiceGroup;
    let mut synth = test_synth();
    synth
        .control()
        .set_group_envelopes_reversed(VoiceGroup::First, true);
    let saved = synth.control().get_current_patch();
    assert_eq!(saved.reversed_envelopes, 0b0101_0101);

    let mut buffer = [0; 512];
    let bytes = postcard::to_slice(&saved, &mut buffer).unwrap();
    let restored = Patch::from_postcard(bytes).unwrap();
    assert_eq!(restored.reversed_envelopes, saved.reversed_envelopes);
    assert!(synth.control().replace_stored_patch(0, restored));
    synth
        .control()
        .set_group_envelopes_reversed(VoiceGroup::All, false);
    synth.load_patch(0);
    assert_eq!(
        synth.control().get_current_patch().reversed_envelopes,
        0b0101_0101
    );
    synth
        .control()
        .set_group_envelopes_reversed(VoiceGroup::Second, true);
    assert_eq!(
        synth.control().get_current_patch().reversed_envelopes,
        u8::MAX
    );
    let patch = synth.control().get_current_patch();
    let bytes = postcard::to_slice(&patch, &mut buffer).unwrap();
    assert_eq!(
        Patch::from_postcard(bytes).unwrap().reversed_envelopes,
        u8::MAX
    );
}

#[test]
fn envelope_key_cycles_modes_per_group_and_preserves_them_on_reload() {
    use crate::voice_selection::{EnvelopeMode, cycle_envelope_mode, routed_envelope_mode};
    use little_weirdo::synth::control::VoiceGroup;

    let mut synth = test_synth();
    for expected in [
        EnvelopeMode::NormalLog,
        EnvelopeMode::ReverseLinear,
        EnvelopeMode::ReverseLog,
        EnvelopeMode::NormalLinear,
    ] {
        cycle_envelope_mode(&mut synth, VoiceGroup::First);
        let patch = synth.control().get_current_patch();
        assert_eq!(routed_envelope_mode(&patch, VoiceGroup::First), expected);
        assert_eq!(
            routed_envelope_mode(&patch, VoiceGroup::Second),
            EnvelopeMode::NormalLinear
        );
    }

    cycle_envelope_mode(&mut synth, VoiceGroup::First);
    cycle_envelope_mode(&mut synth, VoiceGroup::First);
    cycle_envelope_mode(&mut synth, VoiceGroup::First);
    let saved = synth.control().get_current_patch();
    assert_eq!(saved.reversed_envelopes, 0b0101_0101);
    assert_eq!(saved.logarithmic_envelopes, 0b0101_0101);
    let mut buffer = [0; 512];
    let restored = Patch::from_postcard(postcard::to_slice(&saved, &mut buffer).unwrap()).unwrap();
    assert!(synth.control().replace_stored_patch(0, restored));
    cycle_envelope_mode(&mut synth, VoiceGroup::All);
    synth.load_patch(0).unwrap();
    let loaded = synth.control().get_current_patch();
    assert_eq!(
        routed_envelope_mode(&loaded, VoiceGroup::First),
        EnvelopeMode::ReverseLog
    );
    assert_eq!(
        routed_envelope_mode(&loaded, VoiceGroup::Second),
        EnvelopeMode::NormalLinear
    );
}

#[test]
fn patches_before_curve_field_keep_reverse_and_default_to_linear() {
    use little_weirdo::synth::control::VoiceGroup;

    let mut synth = test_synth();
    synth
        .control()
        .set_group_envelopes_reversed(VoiceGroup::First, true);
    let patch = synth.control().get_current_patch();
    let mut buffer = [0; 512];
    let bytes = postcard::to_slice(&patch, &mut buffer).unwrap();
    let legacy = Patch::from_postcard(&bytes[..bytes.len() - 1]).unwrap();
    assert_eq!(legacy.reversed_envelopes, 0b0101_0101);
    assert_eq!(legacy.logarithmic_envelopes, 0);
}

#[test]
fn patches_without_envelope_modes_default_to_normal() {
    let mut synth = test_synth();
    let patch = synth.control().get_current_patch();
    let mut buffer = [0; 512];
    let bytes = postcard::to_slice(&patch, &mut buffer).unwrap();
    let legacy = Patch::from_postcard(&bytes[..bytes.len() - 1]).unwrap();
    assert_eq!(legacy.reversed_envelopes, 0);
    assert_eq!(
        legacy.external_filter_config.is_some(),
        patch.external_filter_config.is_some()
    );
    for bytes in [
        include_bytes!("../../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp")
            .as_slice(),
        include_bytes!("../../../soundbank/data/squeaky_weirdo/patches/bank0/fm.lwp").as_slice(),
    ] {
        assert_eq!(Patch::from_postcard(bytes).unwrap().reversed_envelopes, 0);
    }
}
