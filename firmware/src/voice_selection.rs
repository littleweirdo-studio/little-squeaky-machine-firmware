use little_weirdo::synth::{
    Synth,
    control::VoiceGroup,
    envelope::{EnvelopConfiguration, EnvelopeCurve},
    patch::{Patch, SynthMode},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum FmWaveformSelection {
    #[default]
    Carrier,
    Modulator,
}

impl FmWaveformSelection {
    pub(crate) fn toggle(&mut self) {
        *self = match self {
            Self::Carrier => Self::Modulator,
            Self::Modulator => Self::Carrier,
        };
    }

    pub(crate) fn waveform(self, patch: &Patch) -> u16 {
        match self {
            Self::Carrier => {
                u16::from(patch.waveform_banks.fm_carrier) * 100
                    + u16::from(patch.fm_config.carrier_waveform)
            }
            Self::Modulator => {
                u16::from(patch.waveform_banks.fm_modulator) * 100
                    + u16::from(patch.fm_config.modulator_waveform)
            }
        }
    }

    pub(crate) fn adjust(self, synth: &mut Synth, clockwise: bool) {
        match self {
            Self::Carrier => synth.control().adjust_fm_carrier_waveform(clockwise),
            Self::Modulator => synth.control().adjust_fm_modulator_waveform(clockwise),
        }
    }
}

pub(crate) const VOICE_PAGE_KEY_ID: u8 = 15;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum VoicePage {
    #[default]
    Main,
    Tuning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VoiceTuningAction {
    Tune(u8),
    FmRatio(bool),
    FmDepth(bool),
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

    pub(crate) fn tuning_action(
        self,
        encoder: u8,
        clockwise: bool,
        fm_enabled: bool,
    ) -> Option<VoiceTuningAction> {
        match (self, encoder, fm_enabled) {
            (Self::Tuning, 2, true) => Some(VoiceTuningAction::FmRatio(clockwise)),
            (Self::Tuning, 3, true) => Some(VoiceTuningAction::FmDepth(clockwise)),
            _ => self
                .tuning_command(encoder, clockwise)
                .map(VoiceTuningAction::Tune),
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

const MIDI_TO_TIME_MS: [u16; 128] = [
    5, 5, 6, 6, 7, 7, 8, 8, 9, 10, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21, 23, 24, 26, 28, 30,
    32, 35, 37, 40, 43, 46, 50, 53, 57, 61, 66, 71, 76, 82, 88, 95, 102, 109, 117, 126, 135, 145,
    156, 168, 180, 194, 208, 223, 240, 258, 277, 298, 320, 344, 369, 397, 426, 458, 492, 528, 567,
    610, 655, 704, 756, 812, 872, 937, 1007, 1082, 1162, 1249, 1341, 1441, 1548, 1663, 1787, 1920,
    2062, 2216, 2380, 2557, 2747, 2952, 3171, 3407, 3660, 3932, 4224, 4538, 4875, 5238, 5627, 6045,
    6495, 6977, 7496, 8053, 8651, 9294, 9985, 10727, 11525, 12381, 13302, 14290, 15352, 16493,
    17719, 19036, 20451, 21971, 23604, 25359, 27243, 29268, 31444, 33781, 36292, 38989, 41887,
    45000,
];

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

fn routed_envelope_index(patch: &Patch, group: VoiceGroup) -> usize {
    let voice_index = group.representative_index();
    if patch.fm_config.enabled {
        voice_index
    } else {
        usize::from(patch.routering_config.voices_to_envelop[voice_index])
    }
}

pub(crate) fn routed_envelope(patch: &Patch, group: VoiceGroup) -> EnvelopConfiguration {
    patch.envelops[routed_envelope_index(patch, group)]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u16)]
pub(crate) enum EnvelopeMode {
    #[default]
    NormalLinear,
    NormalLog,
    ReverseLinear,
    ReverseLog,
}

impl EnvelopeMode {
    pub(crate) fn from_value(value: u16) -> Option<Self> {
        match value {
            0 => Some(Self::NormalLinear),
            1 => Some(Self::NormalLog),
            2 => Some(Self::ReverseLinear),
            3 => Some(Self::ReverseLog),
            _ => None,
        }
    }

    pub(crate) fn reversed(self) -> bool {
        matches!(self, Self::ReverseLinear | Self::ReverseLog)
    }

    pub(crate) fn curve(self) -> EnvelopeCurve {
        match self {
            Self::NormalLinear | Self::ReverseLinear => EnvelopeCurve::Linear,
            Self::NormalLog | Self::ReverseLog => EnvelopeCurve::Logarithmic,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::NormalLinear => Self::NormalLog,
            Self::NormalLog => Self::ReverseLinear,
            Self::ReverseLinear => Self::ReverseLog,
            Self::ReverseLog => Self::NormalLinear,
        }
    }
}

pub(crate) fn routed_envelope_mode(patch: &Patch, group: VoiceGroup) -> EnvelopeMode {
    let mask = 1 << routed_envelope_index(patch, group);
    match (
        patch.reversed_envelopes & mask != 0,
        patch.logarithmic_envelopes & mask != 0,
    ) {
        (false, false) => EnvelopeMode::NormalLinear,
        (false, true) => EnvelopeMode::NormalLog,
        (true, false) => EnvelopeMode::ReverseLinear,
        (true, true) => EnvelopeMode::ReverseLog,
    }
}

pub(crate) fn cycle_envelope_mode(synth: &mut Synth, group: VoiceGroup) {
    let patch = synth.control().get_current_patch();
    let mode = routed_envelope_mode(&patch, group).next();
    let mut control = synth.control();
    control.set_group_envelope_curve(group, mode.curve());
    control.set_group_envelopes_reversed(group, mode.reversed());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnvelopeCommand {
    Adjust { parameter: u8, clockwise: bool },
    Select,
    Refresh,
    CycleMode,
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
            Self::CycleMode => 10,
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
            10 => Some(Self::CycleMode),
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
#[path = "../tests/unit/voice_selection_tests.rs"]
mod tests;
