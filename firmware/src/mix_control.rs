use little_weirdo::synth::Synth;

const MAX_DIGITAL_GAIN: u16 = 300;

pub(crate) fn adjust_digital_gain(synth: &mut Synth, clockwise: bool) {
    let current = synth
        .control()
        .get_current_patch()
        .digital_gain
        .min(MAX_DIGITAL_GAIN);
    let next = if clockwise {
        current.saturating_add(1).min(MAX_DIGITAL_GAIN)
    } else {
        current.saturating_sub(1)
    };
    synth.control().set_digital_gain(next);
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

    fn test_synth() -> Synth {
        let patch: Patch = serde_json::from_slice(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
        ))
        .unwrap();
        let mut patches = BoxedPatches::new();
        patches.add(BoxedPatch::new(patch));
        let mut waveforms = BoxedWaveforms::new();
        waveforms.add(BoxedWaveform::new(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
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
            include_bytes!("../../soundbank/data/patches/basic_test.lwp").as_slice(),
            include_bytes!("../../soundbank/data/patches/fm.lwp").as_slice(),
        ] {
            assert_eq!(Patch::from_postcard(bytes).unwrap().digital_gain, 100);
        }
    }
}
