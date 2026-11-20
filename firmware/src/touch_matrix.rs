/// Touch matrix modes for selecting chord types when playing keyboard.
/// When a touch button is pressed, it selects a chord mode.
/// When a keyboard key is then pressed, it plays that chord.
/// If no touch button is selected, keyboard plays single notes.
///
/// Touch button mapping:
/// Button 0 → Major (0, 4, 7)
/// Button 1 → Minor (0, 3, 7)
/// Button 2 → Diminished (0, 3, 6)
/// Button 3 → Augmented (0, 4, 8)
/// Button 4 → Suspended 2 (0, 2, 7)
/// Button 5 → Suspended 4 (0, 5, 7)
/// Button 6 → Major 7 (0, 4, 7, 11)
/// Button 7 → Minor 7 (0, 3, 7, 10)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordMode {
    None = 255,
    Major = 0,
    Minor = 1,
    Diminished = 2,
    Augmented = 3,
    Sus2 = 4,
    Sus4 = 5,
    Maj7 = 6,
    Min7 = 7,
}

impl ChordMode {
    /// Convert touch button index to chord mode.
    pub fn from_touch_button(button: u8) -> Self {
        match button {
            0 => ChordMode::Major,
            1 => ChordMode::Minor,
            2 => ChordMode::Diminished,
            3 => ChordMode::Augmented,
            4 => ChordMode::Sus2,
            5 => ChordMode::Sus4,
            6 => ChordMode::Maj7,
            7 => ChordMode::Min7,
            _ => ChordMode::None,
        }
    }

    /// Get the name of the chord mode.
    pub fn name(self) -> &'static str {
        match self {
            ChordMode::None => "Single Note",
            ChordMode::Major => "Major",
            ChordMode::Minor => "Minor",
            ChordMode::Diminished => "Diminished",
            ChordMode::Augmented => "Augmented",
            ChordMode::Sus2 => "Sus 2",
            ChordMode::Sus4 => "Sus 4",
            ChordMode::Maj7 => "Maj 7",
            ChordMode::Min7 => "Min 7",
        }
    }

    /// Get the intervals for this chord mode (in semitones).
    pub fn intervals(self) -> &'static [u8] {
        match self {
            ChordMode::None => &[0],
            ChordMode::Major => &[0, 4, 7],
            ChordMode::Minor => &[0, 3, 7],
            ChordMode::Diminished => &[0, 3, 6],
            ChordMode::Augmented => &[0, 4, 8],
            ChordMode::Sus2 => &[0, 2, 7],
            ChordMode::Sus4 => &[0, 5, 7],
            ChordMode::Maj7 => &[0, 4, 7, 11],
            ChordMode::Min7 => &[0, 3, 7, 10],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chord_mode_from_buttons() {
        assert_eq!(ChordMode::from_touch_button(0), ChordMode::Major);
        assert_eq!(ChordMode::from_touch_button(1), ChordMode::Minor);
        assert_eq!(ChordMode::from_touch_button(7), ChordMode::Min7);
        assert_eq!(ChordMode::from_touch_button(99), ChordMode::None);
    }

    #[test]
    fn test_chord_intervals() {
        assert_eq!(ChordMode::Major.intervals(), &[0, 4, 7]);
        assert_eq!(ChordMode::Min7.intervals(), &[0, 3, 7, 10]);
        assert_eq!(ChordMode::None.intervals(), &[0]);
    }

    #[test]
    fn test_chord_names() {
        assert_eq!(ChordMode::Major.name(), "Major");
        assert_eq!(ChordMode::None.name(), "Single Note");
    }
}
