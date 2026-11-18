use little_weirdo::synth::{
    control::VoiceGroup,
    data::timing::MIDI_TO_TIME_MS,
    envelope::EnvelopConfiguration,
    patch::{Patch, SynthMode},
};

pub(crate) fn envelope_time_ms(value: u8) -> u16 {
    MIDI_TO_TIME_MS[usize::from(value.min(127))]
}

fn envelope_control_value(time_ms: u16) -> u8 {
    (0..=127)
        .min_by_key(|value| envelope_time_ms(*value).abs_diff(time_ms))
        .expect("the MIDI control range is nonempty")
}

pub(crate) fn envelope_values(config: EnvelopConfiguration) -> [u8; 4] {
    [
        envelope_control_value(config.attack_time),
        envelope_control_value(config.decay_time),
        config.sustain_level.clamp(0, 100) as u8,
        envelope_control_value(config.release_time),
    ]
}

pub(crate) fn step_envelope_value(current: u8, parameter: u8, clockwise: bool) -> u8 {
    let maximum = if parameter == 2 { 100 } else { 127 };
    let mut next = current.min(maximum);
    loop {
        let previous = next;
        next = if clockwise {
            next.saturating_add(1).min(maximum)
        } else {
            next.saturating_sub(1)
        };
        if next == previous || parameter == 2 || envelope_time_ms(next) != envelope_time_ms(current)
        {
            return next;
        }
    }
}

pub(crate) fn routed_envelope(patch: &Patch, group: VoiceGroup) -> EnvelopConfiguration {
    let voice_index = group.representative_index();
    let index = if patch.fm_config.enabled {
        voice_index
    } else {
        usize::from(patch.routering_config.voices_to_envelop[voice_index])
    };
    patch.envelops[index]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnvelopeCommand {
    Adjust { parameter: u8, clockwise: bool },
    Select,
    Refresh,
}

impl EnvelopeCommand {
    pub(crate) fn value(self) -> u8 {
        match self {
            Self::Adjust {
                parameter,
                clockwise,
            } => parameter + u8::from(clockwise) * 4,
            Self::Select => 8,
            Self::Refresh => 9,
        }
    }

    pub(crate) fn from_value(value: u8) -> Option<Self> {
        match value {
            0..=7 => Some(Self::Adjust {
                parameter: value % 4,
                clockwise: value >= 4,
            }),
            8 => Some(Self::Select),
            9 => Some(Self::Refresh),
            _ => None,
        }
    }
}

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

    #[test]
    fn envelope_commands_and_routed_patch_values() {
        for parameter in 0..4 {
            for clockwise in [false, true] {
                let command = EnvelopeCommand::Adjust {
                    parameter,
                    clockwise,
                };
                assert_eq!(EnvelopeCommand::from_value(command.value()), Some(command));
            }
        }
        assert_eq!(
            EnvelopeCommand::from_value(8),
            Some(EnvelopeCommand::Select)
        );
        assert_eq!(
            EnvelopeCommand::from_value(9),
            Some(EnvelopeCommand::Refresh)
        );
        assert_eq!(EnvelopeCommand::from_value(10), None);
        assert_eq!(step_envelope_value(0, 0, true), 2);
        assert_eq!(step_envelope_value(2, 0, false), 1);
        assert_eq!(step_envelope_value(127, 0, true), 127);
        assert_eq!(step_envelope_value(100, 2, true), 100);

        let mut patch: Patch = serde_json::from_slice(include_bytes!(
            "../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
        ))
        .unwrap();
        patch.fm_config.enabled = false;
        patch.routering_config.voices_to_envelop[1] = 3;
        patch.envelops[3].attack_time = envelope_time_ms(46);
        patch.envelops[3].sustain_level = 25;
        let values = envelope_values(routed_envelope(&patch, VoiceGroup::Second));
        assert_eq!(values[0], 46);
        assert_eq!(values[2], 25);
        patch.fm_config.enabled = true;
        patch.envelops[0].sustain_level = 62;
        assert_eq!(
            envelope_values(routed_envelope(&patch, VoiceGroup::All))[2],
            62
        );
    }
}
