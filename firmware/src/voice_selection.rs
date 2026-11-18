use little_weirdo::synth::{
    control::VoiceGroup,
    patch::{Patch, SynthMode},
};

#[derive(Clone, Copy, Default)]
pub(crate) enum VoiceSelection {
    #[default]
    First,
    Second,
}

impl VoiceSelection {
    pub(crate) fn group(self, patch: &Patch) -> VoiceGroup {
        if patch.synth_config.mode != SynthMode::QuadPoly || patch.fm_config.enabled {
            VoiceGroup::All
        } else {
            match self {
                Self::First => VoiceGroup::First,
                Self::Second => VoiceGroup::Second,
            }
        }
    }

    pub(crate) fn toggle(&mut self, patch: &Patch) {
        if self.group(patch) != VoiceGroup::All {
            *self = match self {
                Self::First => Self::Second,
                Self::Second => Self::First,
            };
        }
    }
}

pub(crate) fn parameter_event_id(group: VoiceGroup, parameter: u8) -> u8 {
    parameter
        + match group {
            VoiceGroup::All => 0,
            VoiceGroup::First => 8,
            VoiceGroup::Second => 12,
        }
}

pub(crate) fn decode_parameter_event(id: u8) -> Option<(VoiceGroup, u8)> {
    match id {
        0..=3 => Some((VoiceGroup::All, id)),
        8..=11 => Some((VoiceGroup::First, id - 8)),
        12..=15 => Some((VoiceGroup::Second, id - 12)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_is_only_active_for_non_fm_quadpoly() {
        let mut patch: Patch = serde_json::from_slice(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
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

        for mode in [SynthMode::Mono, SynthMode::BiPoly, SynthMode::OctoPoly] {
            patch.synth_config.mode = mode;
            assert_eq!(selected.group(&patch), VoiceGroup::All);
            selected.toggle(&patch);
        }
        patch.synth_config.mode = SynthMode::QuadPoly;
        patch.fm_config.enabled = true;
        assert_eq!(selected.group(&patch), VoiceGroup::All);
        selected.toggle(&patch);
        patch.fm_config.enabled = false;
        assert_eq!(selected.group(&patch), VoiceGroup::First);
    }

    #[test]
    fn parameter_events_identify_their_group_and_parameter() {
        for group in [VoiceGroup::All, VoiceGroup::First, VoiceGroup::Second] {
            for parameter in 0..4 {
                assert_eq!(
                    decode_parameter_event(parameter_event_id(group, parameter)),
                    Some((group, parameter))
                );
            }
        }
        assert_eq!(decode_parameter_event(4), None);
        assert_eq!(decode_parameter_event(16), None);
    }
}
