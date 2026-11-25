use crate::touch_matrix::ChordMode;

const CHORD_MODES: [ChordMode; 9] = [
    ChordMode::None,
    ChordMode::Major,
    ChordMode::Minor,
    ChordMode::Diminished,
    ChordMode::Augmented,
    ChordMode::Sus2,
    ChordMode::Sus4,
    ChordMode::Maj7,
    ChordMode::Min7,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum TiltRoute {
    Off,
    XFilter,
    YFilter,
    XPitch,
    YPitch,
}

impl TiltRoute {
    pub(crate) fn step(self, clockwise: bool) -> Self {
        let current = self as usize;
        let next = if clockwise {
            (current + 1) % 5
        } else {
            (current + 4) % 5
        };
        match next {
            0 => Self::Off,
            1 => Self::XFilter,
            2 => Self::YFilter,
            3 => Self::XPitch,
            _ => Self::YPitch,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::XFilter => "X -> Filter",
            Self::YFilter => "Y -> Filter",
            Self::XPitch => "X -> Pitch",
            Self::YPitch => "Y -> Pitch",
        }
    }

    pub(crate) fn axis(self) -> Option<u8> {
        match self {
            Self::Off => None,
            Self::XFilter | Self::XPitch => Some(0),
            Self::YFilter | Self::YPitch => Some(1),
        }
    }

    pub(crate) fn controls_filter(self) -> bool {
        matches!(self, Self::XFilter | Self::YFilter)
    }

    pub(crate) fn controls_pitch(self) -> bool {
        matches!(self, Self::XPitch | Self::YPitch)
    }

    pub(crate) fn routed_value(self, enabled: bool, axis: u8, raw: i16) -> Option<u8> {
        (enabled && self.axis() == Some(axis)).then(|| normalize_tilt(raw))
    }
}

pub(crate) fn step_chord_mode(current: ChordMode, clockwise: bool) -> ChordMode {
    let index = CHORD_MODES
        .iter()
        .position(|mode| *mode == current)
        .unwrap_or(0);
    let next = if clockwise {
        (index + 1) % CHORD_MODES.len()
    } else {
        (index + CHORD_MODES.len() - 1) % CHORD_MODES.len()
    };
    CHORD_MODES[next]
}

pub(crate) fn normalize_tilt(raw: i16) -> u8 {
    // At the STK8321's default +/-2g range, stationary tilt spans +/-1024 counts.
    let raw = i32::from(raw).clamp(-1024, 1024);
    ((raw + 1024) * 127 / 2048) as u8
}

pub(crate) fn pitch_offset(value: u8) -> i8 {
    (((i16::from(value.min(127)) - 64) * 12) / 63) as i8
}

#[cfg(test)]
#[path = "../tests/unit/sensor_control_tests.rs"]
mod tests;

