use little_weirdo::{
    effects::filter::FilterSlope,
    synth::{Synth, patch::Patch},
};

const CUTOFF_ENCODER_STEPS: u8 = 4;

pub(crate) fn adjust_cutoff(synth: &mut Synth, clockwise: bool, local: bool) {
    let steps = if local { CUTOFF_ENCODER_STEPS } else { 1 };
    for _ in 0..steps {
        synth.control().adjust_filter_cutoff(clockwise);
    }
}

fn needs_internal_slope_fallback(external: bool, slope: FilterSlope) -> bool {
    !external && matches!(slope, FilterSlope::Db24)
}

pub(crate) fn normalize_patch_slope(patch: &mut Patch) {
    if needs_internal_slope_fallback(patch.external_filter, patch.filter_config.slope) {
        patch.filter_config.slope = FilterSlope::Db12;
    }
}

pub(crate) fn normalize_slope(synth: &mut Synth, external: bool) -> bool {
    if needs_internal_slope_fallback(external, synth.control().filter_slope()) {
        synth.control().cycle_filter_slope();
        return true;
    }
    false
}

pub(crate) fn cycle_slope(synth: &mut Synth, external: bool) -> bool {
    if external {
        synth.control().cycle_filter_slope();
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::sync::Arc;
    use little_weirdo::synth::{
        data::{
            patches::{BoxedPatch, BoxedPatches},
            waveforms::{BoxedWaveform, BoxedWaveforms},
        },
        patch::Patch,
    };

    fn synth_with_cutoff(cutoff: u16) -> Synth {
        let mut patch: Patch = serde_json::from_slice(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
        ))
        .unwrap();
        patch.filter_config.cutoff_frequency = cutoff;
        let mut patches = BoxedPatches::new();
        patches.add(BoxedPatch::new(patch));
        let mut waveforms = BoxedWaveforms::new();
        waveforms.add(BoxedWaveform::new(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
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
    fn existing_soundbank_patches_use_the_internal_filter() {
        for bytes in [
            include_bytes!("../../soundbank/data/patches/basic_test.lwp").as_slice(),
            include_bytes!("../../soundbank/data/patches/fm.lwp").as_slice(),
        ] {
            let patch = Patch::from_postcard(bytes).unwrap();
            assert!(!patch.external_filter);
        }
    }

    #[test]
    fn internal_filter_clamps_loaded_and_switched_slopes() {
        let mut synth = synth_with_cutoff(10_000);
        synth.control().set_external_filter(true);
        assert!(cycle_slope(&mut synth, true));
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
        let mut patch = synth.control().get_current_patch();
        patch.external_filter = false;
        patch.filter_config.enabled = false;

        assert!(synth.control().replace_stored_patch(0, patch.clone()));
        synth.load_patch(0);
        assert!(normalize_slope(&mut synth, false));
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
        assert!(!synth.control().filter_settings().0);
        synth.control().toggle_filter();
        assert!(synth.control().filter_settings().0);
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
        assert!(!cycle_slope(&mut synth, false));
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
        normalize_patch_slope(&mut patch);
        assert!(matches!(patch.filter_config.slope, FilterSlope::Db12));

        synth.control().set_external_filter(true);
        assert!(cycle_slope(&mut synth, true));
        assert!(normalize_slope(&mut synth, false));
        synth.control().set_external_filter(false);
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
    }

    #[test]
    fn external_filter_keeps_both_slopes_across_patch_loading() {
        let mut synth = synth_with_cutoff(10_000);
        synth.control().set_external_filter(true);
        assert!(cycle_slope(&mut synth, true));
        let mut patch = synth.control().get_current_patch();
        normalize_patch_slope(&mut patch);
        assert!(matches!(patch.filter_config.slope, FilterSlope::Db24));
        assert!(synth.control().replace_stored_patch(0, patch));
        synth.load_patch(0);
        assert!(!normalize_slope(&mut synth, true));
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db24));
        assert!(cycle_slope(&mut synth, true));
        assert!(matches!(synth.control().filter_slope(), FilterSlope::Db12));
    }
}
