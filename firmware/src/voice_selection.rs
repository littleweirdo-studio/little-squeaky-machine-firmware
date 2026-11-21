use little_weirdo::synth::{
    control::VoiceGroup,
    data::timing::MIDI_TO_TIME_MS,
    envelope::EnvelopConfiguration,
    patch::{Patch, SynthMode},
};

pub(crate) const VOICE_PAGE_KEY_ID: u8 = 15;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum VoicePage {
    #[default]
    Main,
    Tuning,
}

impl VoicePage {
    pub(crate) fn handle_key_down(&mut self, key: u8, active: bool, menu_open: bool) -> bool {
        if key != VOICE_PAGE_KEY_ID || !active || menu_open {
            return false;
        }
        *self = match self {
            Self::Main => Self::Tuning,
            Self::Tuning => Self::Main,
        };
        true
    }

    pub(crate) fn tuning_command(self, encoder: u8, clockwise: bool) -> Option<u8> {
        match (self, encoder) {
            (Self::Tuning, 0..=1) => Some(encoder * 2 + u8::from(clockwise)),
            _ => None,
        }
    }
}

pub(crate) fn step_tuning(current: i8, clockwise: bool) -> i8 {
    if clockwise {
        current.saturating_add(1)
    } else {
        current.saturating_sub(1)
    }
}

pub(crate) fn encode_tuning(value: i8) -> u16 {
    u16::from(value.to_ne_bytes()[0])
}

pub(crate) fn decode_tuning(value: u16) -> Option<i8> {
    u8::try_from(value)
        .ok()
        .map(|value| i8::from_ne_bytes([value]))
}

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
    Third,
    Fourth,
    Fifth,
    Sixth,
    Seventh,
    Eighth,
}

impl VoiceSelection {
    pub(crate) fn group(self, patch: &Patch) -> VoiceGroup {
        match (patch.synth_config.mode, patch.fm_config.enabled, self) {
            (SynthMode::QuadPoly, false, Self::Second) => VoiceGroup::Second,
            (SynthMode::QuadPoly, false, _) => VoiceGroup::First,
            (SynthMode::BiPoly, false, Self::First) => VoiceGroup::BiFirst,
            (SynthMode::BiPoly, false, Self::Second) => VoiceGroup::BiSecond,
            (SynthMode::BiPoly, false, Self::Third) => VoiceGroup::BiThird,
            (SynthMode::BiPoly, false, Self::Fourth) => VoiceGroup::BiFourth,
            (SynthMode::BiPoly, false, _) => VoiceGroup::BiFirst,
            (SynthMode::Mono, false, Self::First) => VoiceGroup::MonoFirst,
            (SynthMode::Mono, false, Self::Second) => VoiceGroup::MonoSecond,
            (SynthMode::Mono, false, Self::Third) => VoiceGroup::MonoThird,
            (SynthMode::Mono, false, Self::Fourth) => VoiceGroup::MonoFourth,
            (SynthMode::Mono, false, Self::Fifth) => VoiceGroup::MonoFifth,
            (SynthMode::Mono, false, Self::Sixth) => VoiceGroup::MonoSixth,
            (SynthMode::Mono, false, Self::Seventh) => VoiceGroup::MonoSeventh,
            (SynthMode::Mono, false, Self::Eighth) => VoiceGroup::MonoEighth,
            _ => VoiceGroup::All,
        }
    }

    pub(crate) fn toggle(&mut self, patch: &Patch) {
        *self = match (patch.synth_config.mode, patch.fm_config.enabled, *self) {
            (SynthMode::BiPoly, false, Self::First) => Self::Second,
            (SynthMode::BiPoly, false, Self::Second) => Self::Third,
            (SynthMode::BiPoly, false, Self::Third) => Self::Fourth,
            (SynthMode::BiPoly, false, Self::Fourth) => Self::First,
            (SynthMode::BiPoly, false, _) => Self::First,
            (SynthMode::QuadPoly, false, Self::First) => Self::Second,
            (SynthMode::QuadPoly, false, _) => Self::First,
            (SynthMode::Mono, false, Self::First) => Self::Second,
            (SynthMode::Mono, false, Self::Second) => Self::Third,
            (SynthMode::Mono, false, Self::Third) => Self::Fourth,
            (SynthMode::Mono, false, Self::Fourth) => Self::Fifth,
            (SynthMode::Mono, false, Self::Fifth) => Self::Sixth,
            (SynthMode::Mono, false, Self::Sixth) => Self::Seventh,
            (SynthMode::Mono, false, Self::Seventh) => Self::Eighth,
            (SynthMode::Mono, false, Self::Eighth) => Self::First,
            _ => *self,
        };
    }
}

pub(crate) fn parameter_event_id(group: VoiceGroup, parameter: u8) -> u8 {
    parameter
        + match group {
            VoiceGroup::All => 0,
            VoiceGroup::First => 8,
            VoiceGroup::Second => 12,
            VoiceGroup::BiFirst => 16,
            VoiceGroup::BiSecond => 20,
            VoiceGroup::BiThird => 24,
            VoiceGroup::BiFourth => 28,
            VoiceGroup::MonoFirst => 32,
            VoiceGroup::MonoSecond => 36,
            VoiceGroup::MonoThird => 40,
            VoiceGroup::MonoFourth => 44,
            VoiceGroup::MonoFifth => 48,
            VoiceGroup::MonoSixth => 52,
            VoiceGroup::MonoSeventh => 56,
            VoiceGroup::MonoEighth => 60,
        }
}

pub(crate) fn decode_parameter_event(id: u8) -> Option<(VoiceGroup, u8)> {
    match id {
        0..=3 => Some((VoiceGroup::All, id)),
        8..=11 => Some((VoiceGroup::First, id - 8)),
        12..=15 => Some((VoiceGroup::Second, id - 12)),
        16..=19 => Some((VoiceGroup::BiFirst, id - 16)),
        20..=23 => Some((VoiceGroup::BiSecond, id - 20)),
        24..=27 => Some((VoiceGroup::BiThird, id - 24)),
        28..=31 => Some((VoiceGroup::BiFourth, id - 28)),
        32..=35 => Some((VoiceGroup::MonoFirst, id - 32)),
        36..=39 => Some((VoiceGroup::MonoSecond, id - 36)),
        40..=43 => Some((VoiceGroup::MonoThird, id - 40)),
        44..=47 => Some((VoiceGroup::MonoFourth, id - 44)),
        48..=51 => Some((VoiceGroup::MonoFifth, id - 48)),
        52..=55 => Some((VoiceGroup::MonoSixth, id - 52)),
        56..=59 => Some((VoiceGroup::MonoSeventh, id - 56)),
        60..=63 => Some((VoiceGroup::MonoEighth, id - 60)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_pages_route_only_the_tuning_encoders() {
        let mut page = VoicePage::default();
        assert!(page.tuning_command(0, true).is_none());
        assert!(!page.handle_key_down(VOICE_PAGE_KEY_ID, false, false));
        assert!(!page.handle_key_down(VOICE_PAGE_KEY_ID, true, true));
        assert!(!page.handle_key_down(0, true, false));
        assert!(page.handle_key_down(VOICE_PAGE_KEY_ID, true, false));
        assert_eq!(page.tuning_command(0, false), Some(0));
        assert_eq!(page.tuning_command(0, true), Some(1));
        assert_eq!(page.tuning_command(1, false), Some(2));
        assert_eq!(page.tuning_command(1, true), Some(3));
        assert_eq!(page.tuning_command(2, true), None);
        assert_eq!(page.tuning_command(3, true), None);
        assert!(page.handle_key_down(VOICE_PAGE_KEY_ID, true, false));
        assert!(page.tuning_command(1, true).is_none());
    }

    #[test]
    fn tuning_steps_saturate_and_signed_values_round_trip() {
        assert_eq!(step_tuning(i8::MIN, false), i8::MIN);
        assert_eq!(step_tuning(i8::MAX, true), i8::MAX);
        assert_eq!(step_tuning(-1, true), 0);
        for value in i8::MIN..=i8::MAX {
            assert_eq!(decode_tuning(encode_tuning(value)), Some(value));
        }
        assert_eq!(decode_tuning(256), None);
    }

    #[test]
    fn selection_cycles_for_layered_modes_only_without_fm() {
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

        patch.synth_config.mode = SynthMode::BiPoly;
        for expected in [
            VoiceGroup::BiFirst,
            VoiceGroup::BiSecond,
            VoiceGroup::BiThird,
            VoiceGroup::BiFourth,
        ] {
            assert_eq!(selected.group(&patch), expected);
            selected.toggle(&patch);
        }
        assert_eq!(selected.group(&patch), VoiceGroup::BiFirst);
        patch.fm_config.enabled = true;
        assert_eq!(selected.group(&patch), VoiceGroup::All);
        selected.toggle(&patch);
        patch.fm_config.enabled = false;
        assert_eq!(selected.group(&patch), VoiceGroup::BiFirst);

        patch.synth_config.mode = SynthMode::Mono;
        for expected in [
            VoiceGroup::MonoFirst,
            VoiceGroup::MonoSecond,
            VoiceGroup::MonoThird,
            VoiceGroup::MonoFourth,
            VoiceGroup::MonoFifth,
            VoiceGroup::MonoSixth,
            VoiceGroup::MonoSeventh,
            VoiceGroup::MonoEighth,
        ] {
            assert_eq!(selected.group(&patch), expected);
            selected.toggle(&patch);
        }
        assert_eq!(selected.group(&patch), VoiceGroup::MonoFirst);
        patch.fm_config.enabled = true;
        assert_eq!(selected.group(&patch), VoiceGroup::All);
        selected.toggle(&patch);
        patch.fm_config.enabled = false;
        assert_eq!(selected.group(&patch), VoiceGroup::MonoFirst);
        patch.synth_config.mode = SynthMode::OctoPoly;
        assert_eq!(selected.group(&patch), VoiceGroup::All);
        selected.toggle(&patch);
        patch.synth_config.mode = SynthMode::QuadPoly;
        patch.fm_config.enabled = true;
        assert_eq!(selected.group(&patch), VoiceGroup::All);
        selected.toggle(&patch);
        patch.fm_config.enabled = false;
        assert_eq!(selected.group(&patch), VoiceGroup::First);
    }

    #[test]
    fn parameter_events_identify_their_group_and_parameter() {
        for group in [
            VoiceGroup::All,
            VoiceGroup::First,
            VoiceGroup::Second,
            VoiceGroup::BiFirst,
            VoiceGroup::BiSecond,
            VoiceGroup::BiThird,
            VoiceGroup::BiFourth,
            VoiceGroup::MonoFirst,
            VoiceGroup::MonoSecond,
            VoiceGroup::MonoThird,
            VoiceGroup::MonoFourth,
            VoiceGroup::MonoFifth,
            VoiceGroup::MonoSixth,
            VoiceGroup::MonoSeventh,
            VoiceGroup::MonoEighth,
        ] {
            for parameter in 0..4 {
                assert_eq!(
                    decode_parameter_event(parameter_event_id(group, parameter)),
                    Some((group, parameter))
                );
            }
        }
        assert_eq!(decode_parameter_event(4), None);
        assert_eq!(decode_parameter_event(64), None);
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
