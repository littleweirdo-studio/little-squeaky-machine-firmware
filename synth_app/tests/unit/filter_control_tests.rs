use super::*;
use alloc::sync::Arc;
use little_weirdo::{
    effects::filter::{shelf_gain_db, FilterSlope, KindOfFilter},
    synth::{
        data::{
            patches::{BoxedPatch, BoxedPatches},
            waveforms::{BoxedWaveform, BoxedWaveforms},
        },
        patch::Patch,
    },
};

fn synth_with_cutoff(cutoff: u16) -> Synth {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    patch.filter_config.cutoff_frequency = cutoff;
    let mut patches = BoxedPatches::new();
    patches.add(BoxedPatch::new(patch));
    let mut waveforms = BoxedWaveforms::new();
    waveforms.add(BoxedWaveform::new(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
    )));
    Synth::new(44_100, 0, Arc::new(patches), Arc::new(waveforms))
}

#[test]
fn encoder_sweeps_faster_and_saturates_at_both_ends() {
    let mut synth = synth_with_cutoff(10_000);
    adjust_cutoff(&mut synth, true, true);
    assert_eq!(synth.control().filter_settings().1, 12_000);
    adjust_cutoff(&mut synth, false, true);
    assert_eq!(synth.control().filter_settings().1, 10_000);
    for _ in 0..40 {
        adjust_cutoff(&mut synth, false, true);
    }
    assert_eq!(synth.control().filter_settings().1, 0);
    for _ in 0..33 {
        adjust_cutoff(&mut synth, true, true);
    }
    assert_eq!(synth.control().filter_settings().1, u16::MAX);
}

#[test]
fn received_midi_cutoff_retains_single_step() {
    let mut synth = synth_with_cutoff(10_000);
    adjust_cutoff(&mut synth, true, false);
    assert_eq!(synth.control().filter_settings().1, 10_500);
    adjust_cutoff(&mut synth, false, false);
    assert_eq!(synth.control().filter_settings().1, 10_000);
}

#[test]
fn tilt_changes_the_selected_filter_over_the_stationary_tilt_range() {
    use crate::sensor_control::TiltRoute;

    let mut synth = synth_with_cutoff(10_000);
    for (raw, expected) in [(-1024, 0), (0, 63 * 255), (1024, 127 * 255)] {
        let value = TiltRoute::XFilter.routed_value(true, 0, raw).unwrap();
        set_tilt_cutoff(&mut synth, value);
        assert_eq!(
            synth.control().filter_config(false).cutoff_frequency,
            expected
        );
    }

    synth.control().set_external_filter(true);
    let internal_cutoff = synth.control().filter_config(false).cutoff_frequency;
    let value = TiltRoute::YFilter.routed_value(true, 1, -1024).unwrap();
    set_tilt_cutoff(&mut synth, value);
    assert_eq!(synth.control().filter_config(true).cutoff_frequency, 0);
    assert_eq!(
        synth.control().filter_config(false).cutoff_frequency,
        internal_cutoff
    );
}

#[test]
fn existing_soundbank_patches_use_the_internal_filter() {
    for bytes in [
        include_bytes!("../../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp")
            .as_slice(),
        include_bytes!("../../../soundbank/data/squeaky_weirdo/patches/bank0/fm.lwp").as_slice(),
    ] {
        let patch = Patch::from_postcard(bytes).unwrap();
        assert!(!patch.external_filter);
    }
}

#[test]
fn internal_filter_keeps_24db_when_loading_and_switching_sources() {
    let mut synth = synth_with_cutoff(10_000);
    cycle_slope(&mut synth);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
    let mut patch = synth.control().get_current_patch();
    patch.external_filter = false;
    patch.filter_config.enabled = false;

    assert!(synth.control().replace_stored_patch(0, patch));
    synth.load_patch(0);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
    assert!(!synth.control().filter_settings().0);
    synth.control().toggle_filter();
    assert!(synth.control().filter_settings().0);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));

    synth.control().set_external_filter(true);
    synth.control().set_external_filter(false);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
    cycle_slope(&mut synth);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
}

#[test]
fn external_filter_keeps_both_slopes_across_patch_loading() {
    let mut synth = synth_with_cutoff(10_000);
    synth.control().set_external_filter(true);
    cycle_slope(&mut synth);
    let patch = synth.control().get_current_patch();
    assert!(matches!(
        patch.external_filter_config.unwrap().slope,
        FilterSlope::Db24
    ));
    assert!(matches!(patch.filter_config.slope, FilterSlope::Db12));
    assert!(synth.control().replace_stored_patch(0, patch));
    synth.load_patch(0);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
    cycle_slope(&mut synth);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
}

#[test]
fn selected_filter_edits_do_not_change_the_other_filter() {
    let mut synth = synth_with_cutoff(10_000);
    let internal_enabled = synth.control().filter_settings().0;
    synth.control().set_external_filter(true);
    if !synth.control().filter_settings().0 {
        synth.control().toggle_filter();
    }
    adjust_cutoff(&mut synth, true, true);
    for _ in 0..4 {
        synth.control().cycle_filter_kind(true);
    }
    synth.control().adjust_filter_resonance(true);
    cycle_slope(&mut synth);
    synth.control().set_external_filter(false);
    assert_eq!(synth.control().filter_settings().0, internal_enabled);
    assert_eq!(synth.control().filter_settings().1, 10_000);
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));

    let saved = synth.control().get_current_patch();
    assert!(saved.external_filter_config.unwrap().enabled);
    assert!(synth.control().replace_stored_patch(0, saved));
    synth.load_patch(0);
    synth.control().set_external_filter(true);
    assert_eq!(synth.control().filter_settings().1, 12_000);
    assert!(matches!(
        synth.control().filter_config(true).kind_of_filter,
        KindOfFilter::LowShelf
    ));
    assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
    assert!(synth.control().filter_settings().0);
}

#[test]
fn shelf_gain_steps_one_db_and_clamps_at_both_ends() {
    let mut synth = synth_with_cutoff(10_000);
    for _ in 0..4 {
        synth.control().cycle_filter_kind(true);
    }
    assert!(matches!(
        synth.control().get_current_patch().filter_config.kind_of_filter,
        KindOfFilter::LowShelf
    ));
    for _ in 0..30 {
        synth.control().adjust_filter_resonance(false);
    }
    for expected in -12..=12 {
        assert_eq!(shelf_gain_db(synth.control().filter_settings().2), expected);
        synth.control().adjust_filter_resonance(true);
    }
    assert_eq!(shelf_gain_db(synth.control().filter_settings().2), 12);
    synth.control().cycle_filter_kind(true);
    assert!(matches!(
        synth.control().get_current_patch().filter_config.kind_of_filter,
        KindOfFilter::HighShelf
    ));
    synth.control().adjust_filter_resonance(false);
    assert_eq!(shelf_gain_db(synth.control().filter_settings().2), 11);
}
