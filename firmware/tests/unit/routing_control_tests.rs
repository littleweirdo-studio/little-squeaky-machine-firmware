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
fn filter_amount_is_bounded_and_survives_patch_save() {
    let mut synth = test_synth();
    synth.control().set_lfo_filter_amount(0);
    adjust_filter_amount(&mut synth, false);
    assert_eq!(synth.control().lfo_filter_amount(), 0);
    adjust_filter_amount(&mut synth, true);
    assert_eq!(synth.control().lfo_filter_amount(), 1);
    synth.control().set_lfo_filter_amount(99);
    adjust_filter_amount(&mut synth, true);
    adjust_filter_amount(&mut synth, true);
    assert_eq!(synth.control().lfo_filter_amount(), 100);
    adjust_filter_amount(&mut synth, false);
    let patch = synth.control().get_current_patch();
    let mut buffer = [0; 512];
    let restored = Patch::from_postcard(postcard::to_slice(&patch, &mut buffer).unwrap()).unwrap();
    assert_eq!(restored.lfo_to_filter_amount, 99);
    assert!(synth.control().replace_stored_patch(0, restored));
    synth.control().set_lfo_filter_amount(0);
    synth.load_patch(0).unwrap();
    assert_eq!(synth.control().lfo_filter_amount(), 99);
}

#[test]
fn disabling_balance_preserves_other_routing_and_filter_amount() {
    let mut synth = test_synth();
    synth.control().set_lfo_routing(1, 2, 123, 3);
    synth.control().set_lfo_filter_amount(42);
    disable_balance_routing(&mut synth);
    let patch = synth.control().get_current_patch();
    assert_eq!(patch.routering_config.lfo_to_filter, 1);
    assert_eq!(patch.routering_config.lfo_to_freq, 2);
    assert_eq!(patch.routering_config.lfo_to_freq_amount, 123);
    assert_eq!(patch.routering_config.lfo_to_balance, -1);
    assert_eq!(patch.lfo_to_filter_amount, 42);
}