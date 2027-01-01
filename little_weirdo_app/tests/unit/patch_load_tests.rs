use super::*;
use alloc::sync::Arc;
use little_weirdo::synth::{
    data::{
        patches::{BoxedPatch, BoxedPatches},
        waveforms::{BoxedWaveform, BoxedWaveforms},
    },
    patch::{Patch, SynthMode},
};

fn synth_with_patches(previous_mode: SynthMode, shared_envelope: bool) -> Synth {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../soundbank/data/squeaky_weirdo/patches/src/basic_test3.json"
    ))
    .unwrap();
    patch.synth_config.mode = previous_mode;
    if shared_envelope {
        patch.routering_config.voices_to_envelop.fill(0);
    }
    for voice in &mut patch.voices {
        voice.soundbank_index = 0;
        voice.glide = false;
        voice.detune = 0;
        voice.freq_detune = 0;
        voice.grains = false;
    }
    for envelope in &mut patch.envelops {
        envelope.attack_time = 0;
        envelope.decay_time = 0;
        envelope.sustain_level = 100;
    }
    let mut patches = BoxedPatches::new();
    patches.add(BoxedPatch::new(patch.clone()));
    patch.synth_config.mode = SynthMode::QuadPoly;
    patches.add(BoxedPatch::new(patch));
    let mut waveforms = BoxedWaveforms::new();
    waveforms.add(BoxedWaveform::new(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
    )));
    Synth::new(44_100, 0, Arc::new(patches), Arc::new(waveforms))
}

#[test]
fn rejected_patch_does_not_stop_the_current_note() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, false);
    synth.note_on(60, 127);
    assert!((0..4000).any(|_| synth.clock_and_output() != [0, 0]));
    assert_eq!(load_patch(&mut synth, 99), Err(PatchError::UnknownPatch(99)));
    assert!((0..4000).any(|_| synth.clock_and_output() != [0, 0]));
}

#[test]
fn patch_load_disables_balance_routing_and_preserves_filter_depth() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, false);
    let mut patch = synth.control().get_current_patch();
    patch.routering_config.lfo_to_filter = 1;
    patch.routering_config.lfo_to_freq = 2;
    patch.routering_config.lfo_to_freq_amount = 123;
    patch.routering_config.lfo_to_balance = 3;
    patch.lfo_to_filter_amount = 42;
    assert!(synth.control().replace_stored_patch(1, patch));

    load_patch(&mut synth, 1).unwrap();
    let loaded = synth.control().get_current_patch();
    assert_eq!(loaded.routering_config.lfo_to_filter, 1);
    assert_eq!(loaded.routering_config.lfo_to_freq, 2);
    assert_eq!(loaded.routering_config.lfo_to_freq_amount, 123);
    assert_eq!(loaded.routering_config.lfo_to_balance, -1);
    assert_eq!(loaded.lfo_to_filter_amount, 42);
}

#[test]
fn patch_load_clears_previous_voice_slots_for_a_quadpoly_chord() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, false);
    synth.note_on(48, 127);
    synth.note_on(50, 127);

    load_patch(&mut synth, 1).unwrap();
    synth.note_on(60, 0);
    synth.note_on(64, 0);
    synth.note_on(67, 127);

    assert!((0..4000).any(|_| synth.clock_and_output() != [0, 0]));
}

#[test]
fn loading_quadpoly_after_mono_restores_all_four_voice_slots() {
    let mut synth = synth_with_patches(SynthMode::Mono, false);
    synth.note_on(48, 127);

    load_patch(&mut synth, 1).unwrap();
    synth.note_on(60, 0);
    synth.note_on(64, 0);
    synth.note_on(67, 0);
    synth.note_on(72, 127);

    assert!((0..4000).any(|_| synth.clock_and_output() != [0, 0]));
}

#[test]
fn shared_envelope_patch_does_not_reopen_released_chord_voice() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, false);
    let mut patch = synth.control().get_current_patch();
    patch.routering_config.voices_to_envelop.fill(0);
    patch.envelops[0].release_time = 5;
    patch.mixer_config.gain_voices = [0, 0, 100, 100, 0, 0, 0, 0];
    assert!(synth.control().replace_stored_patch(1, patch));
    load_patch(&mut synth, 1).unwrap();

    synth.note_on(60, 127);
    synth.note_on(64, 127);
    assert!((0..500).any(|_| synth.clock_and_output() != [0, 0]));
    synth.note_off(60);
    synth.note_off(64);
    for _ in 0..500 {
        synth.clock_and_output();
    }

    synth.note_on(67, 127);
    assert!((0..500).all(|_| synth.clock_and_output() == [0, 0]));
}

#[test]
fn releasing_one_note_does_not_close_another_notes_shared_envelope() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, false);
    let mut patch = synth.control().get_current_patch();
    patch.routering_config.voices_to_envelop.fill(0);
    patch.envelops[0].release_time = 5;
    patch.mixer_config.gain_voices = [0, 0, 100, 100, 0, 0, 0, 0];
    assert!(synth.control().replace_stored_patch(1, patch));
    load_patch(&mut synth, 1).unwrap();
    synth.note_on(60, 127);
    synth.note_on(64, 127);
    for _ in 0..500 {
        synth.clock_and_output();
    }

    synth.note_off(60);
    for _ in 0..500 {
        synth.clock_and_output();
    }
    assert!((0..500).any(|_| synth.clock_and_output() != [0, 0]));
}

#[test]
fn released_note_keeps_its_tail_when_another_note_starts() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, false);
    let mut patch = synth.control().get_current_patch();
    patch.routering_config.voices_to_envelop.fill(0);
    patch.envelops[0].release_time = 20;
    patch.mixer_config.gain_voices = [0, 0, 100, 100, 0, 0, 0, 0];
    assert!(synth.control().replace_stored_patch(1, patch));
    load_patch(&mut synth, 1).unwrap();
    synth.note_on(60, 127);
    synth.note_on(64, 127);
    for _ in 0..500 {
        synth.clock_and_output();
    }

    synth.note_off(60);
    synth.note_off(64);
    synth.note_on(67, 127);
    assert!((0..100).any(|_| synth.clock_and_output() != [0, 0]));
    for _ in 0..1000 {
        synth.clock_and_output();
    }
    assert!((0..500).all(|_| synth.clock_and_output() == [0, 0]));
}

#[test]
fn shared_envelope_settings_are_preserved_on_start_and_after_disabling_fm() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly, true);
    let patch = synth.control().get_current_patch();
    assert_eq!(
        patch.routering_config.voices_to_envelop,
        [0, 1, 2, 3, 4, 5, 6, 7]
    );
    for envelope in patch.envelops {
        assert_eq!(envelope.attack_time, 0);
        assert_eq!(envelope.sustain_level, 100);
    }

    let mut fm_patch = patch;
    fm_patch.fm_config.enabled = true;
    fm_patch.routering_config.voices_to_envelop.fill(0);
    assert!(synth.control().replace_stored_patch(1, fm_patch));
    load_patch(&mut synth, 1).unwrap();
    synth.control().set_fm_enabled(false);
    let patch = synth.control().get_current_patch();
    assert_eq!(
        patch.routering_config.voices_to_envelop,
        [0, 1, 2, 3, 4, 5, 6, 7]
    );
    for envelope in patch.envelops {
        assert_eq!(envelope.attack_time, 0);
        assert_eq!(envelope.sustain_level, 100);
    }
}
