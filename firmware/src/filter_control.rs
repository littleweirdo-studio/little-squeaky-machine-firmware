use little_weirdo::synth::Synth;

const CUTOFF_ENCODER_STEPS: u8 = 4;

pub(crate) fn adjust_cutoff(synth: &mut Synth, clockwise: bool, local: bool) {
    let steps = if local { CUTOFF_ENCODER_STEPS } else { 1 };
    for _ in 0..steps {
        synth.control().adjust_filter_cutoff(clockwise);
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
}
