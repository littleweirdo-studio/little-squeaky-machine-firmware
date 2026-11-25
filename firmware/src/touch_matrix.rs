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
            ChordMode::None => " ⇒ Nope ",
            ChordMode::Major => " ⇒ Maj ♫ ",
            ChordMode::Minor => " ⇒ Min ♫ ",
            ChordMode::Diminished => " ⇒ Dim ♫ ",
            ChordMode::Augmented => " ⇒ Aug ♫ ",
            ChordMode::Sus2 => " ⇒ Sus 2 ♫ ",
            ChordMode::Sus4 => " ⇒ Sus 4 ♫ ",
            ChordMode::Maj7 => " ⇒ Maj 7 ♫ ",
            ChordMode::Min7 => " ⇒ Min 7 ♫ ",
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
#[path = "../tests/unit/touch_matrix_tests.rs"]
mod tests;

