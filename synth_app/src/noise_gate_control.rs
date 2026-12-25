use core::sync::atomic::{AtomicU8, Ordering};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use little_weirdo::effects::noise_gate::NoiseGateConfiguration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GateCommand {
    ToggleInput,
    ToggleSynth,
    StepThreshold(bool),
    Refresh,
}

pub(crate) static GATE_COMMANDS: Channel<CriticalSectionRawMutex, GateCommand, 16> = Channel::new();
static GATE_SWITCHES: AtomicU8 = AtomicU8::new(0);

pub(crate) fn rotation(encoder: u8, clockwise: bool) -> Option<GateCommand> {
    match encoder {
        0 => Some(GateCommand::StepThreshold(clockwise)),
        _ => None,
    }
}

pub(crate) fn apply(config: &mut NoiseGateConfiguration, command: GateCommand) {
    match command {
        GateCommand::ToggleInput => config.input_enabled = !config.input_enabled,
        GateCommand::ToggleSynth => config.synth_enabled = !config.synth_enabled,
        GateCommand::StepThreshold(clockwise) => {
            config.threshold_db = if clockwise {
                config.threshold_db.saturating_sub(3)
            } else {
                config.threshold_db.saturating_add(3).min(90)
            };
        }
        GateCommand::Refresh => {}
    }
}

pub(crate) fn publish_switches(config: NoiseGateConfiguration) {
    let switches = 4 | u8::from(config.input_enabled) | (u8::from(config.synth_enabled) << 1);
    if GATE_SWITCHES.swap(switches, Ordering::AcqRel) != switches {
        crate::encoder_highlights::EFFECT_SWITCH_CHANGED.signal(());
    }
}

pub(crate) fn switch_states() -> [Option<bool>; 2] {
    let switches = GATE_SWITCHES.load(Ordering::Acquire);
    if switches & 4 == 0 {
        [None, None]
    } else {
        [Some(switches & 1 != 0), Some(switches & 2 != 0)]
    }
}

pub(crate) fn encode(config: NoiseGateConfiguration) -> u16 {
    u16::from(config.input_enabled)
        | (u16::from(config.synth_enabled) << 1)
        | (u16::from(config.threshold_db) << 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use little_weirdo::synth::patch::Patch;

    fn patch() -> Patch {
        serde_json::from_slice(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
        ))
        .unwrap()
    }

    #[test]
    fn gate_commands_adjust_independent_switches_and_threshold() {
        let mut config = NoiseGateConfiguration::default();
        apply(&mut config, GateCommand::ToggleInput);
        apply(&mut config, GateCommand::ToggleSynth);
        apply(&mut config, GateCommand::StepThreshold(true));
        assert_eq!(encode(config), (45 << 2) | 3);
        for _ in 0..50 {
            apply(&mut config, GateCommand::StepThreshold(false));
        }
        assert_eq!(config.threshold_db, 90);
        apply(&mut config, GateCommand::ToggleInput);
        assert!(config.synth_enabled);
        assert!(!config.input_enabled);
        apply(&mut config, GateCommand::ToggleSynth);
        assert!(!config.synth_enabled);
    }

    #[test]
    fn gate_menu_only_first_encoder_adjusts_threshold() {
        for clockwise in [false, true] {
            assert_eq!(
                rotation(0, clockwise),
                Some(GateCommand::StepThreshold(clockwise))
            );
            for encoder in 1..=4 {
                assert_eq!(rotation(encoder, clockwise), None);
            }
        }
    }

    #[test]
    fn gate_key_lights_follow_published_switch_states() {
        let mut config = NoiseGateConfiguration::default();
        config.input_enabled = true;
        config.synth_enabled = false;
        publish_switches(config);
        assert_eq!(switch_states(), [Some(true), Some(false)]);
        apply(&mut config, GateCommand::ToggleInput);
        apply(&mut config, GateCommand::ToggleSynth);
        publish_switches(config);
        assert_eq!(switch_states(), [Some(false), Some(true)]);
    }

    #[test]
    fn patch_roundtrip_preserves_gate_and_reads_older_bank_formats() {
        let mut original = patch();
        let mut bytes = [0; 2048];
        let old_without_banks = postcard::to_slice(&original, &mut bytes).unwrap();
        assert_eq!(
            Patch::from_postcard(old_without_banks).unwrap().noise_gate,
            NoiseGateConfiguration::default()
        );
        original.waveform_banks.voices[0] = 2;
        let old_with_banks = postcard::to_slice(&original, &mut bytes).unwrap();
        let restored = Patch::from_postcard(old_with_banks).unwrap();
        assert_eq!(restored.waveform_banks.voices[0], 2);
        assert_eq!(restored.noise_gate, NoiseGateConfiguration::default());
        for bank in [0, 2] {
            original.waveform_banks.voices[0] = bank;
            original.noise_gate = NoiseGateConfiguration {
                input_enabled: true,
                synth_enabled: true,
                threshold_db: 60,
            };
            let encoded = postcard::to_slice(&original, &mut bytes).unwrap();
            let restored = Patch::from_postcard(encoded).unwrap();
            assert_eq!(restored.noise_gate, original.noise_gate);
            assert_eq!(restored.waveform_banks.voices[0], bank);
        }
    }

    #[test]
    fn gate_rejects_invalid_patch_thresholds() {
        let mut patch = patch();
        patch.noise_gate.threshold_db = 91;
        assert_eq!(
            patch.validate(
                &little_weirdo::synth::sample_voice::BoxedSamples::new(),
                &little_weirdo::synth::data::waveforms::BoxedWaveforms::new(),
            ),
            Err(little_weirdo::synth::patch::PatchError::InvalidNoiseGateThreshold)
        );
    }
}
