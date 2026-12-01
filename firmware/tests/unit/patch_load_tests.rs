use super::*;
use alloc::sync::Arc;
use little_weirdo::synth::{
    data::{
        patches::{BoxedPatch, BoxedPatches},
        waveforms::{BoxedWaveform, BoxedWaveforms},
    },
    patch::{Patch, SynthMode},
};

fn synth_with_patches(previous_mode: SynthMode) -> Synth {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../soundbank/data/patches/src/basic_test3.json"
    ))
    .unwrap();
    patch.synth_config.mode = previous_mode;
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
fn patch_load_clears_previous_voice_slots_for_a_quadpoly_chord() {
    let mut synth = synth_with_patches(SynthMode::QuadPoly);
    synth.note_on(48, 127);
    synth.note_on(50, 127);

    load_patch(&mut synth, 1);
    synth.note_on(60, 0);
    synth.note_on(64, 0);
    synth.note_on(67, 127);

    assert!((0..4000).any(|_| synth.clock_and_output() != [0, 0]));
}

#[test]
fn loading_quadpoly_after_mono_restores_all_four_voice_slots() {
    let mut synth = synth_with_patches(SynthMode::Mono);
    synth.note_on(48, 127);

    load_patch(&mut synth, 1);
    synth.note_on(60, 0);
    synth.note_on(64, 0);
    synth.note_on(67, 0);
    synth.note_on(72, 127);

    assert!((0..4000).any(|_| synth.clock_and_output() != [0, 0]));
}
