/// Touch matrix modes for playing notes and chords.
/// Provides two modes:
/// - Mode 1: Single note per touch button (C, D, E, F, G, A, B, C)
/// - Mode 2: Major 7 chord per touch button
///
/// Usage:
/// - Each touch button (0-7) plays a specific note based on the diatonic scale
/// - In SingleNote mode, pressing a button plays that single note
/// - In Chord mode, pressing a button plays a major 7 chord built on that note
/// - Switch modes via MIDI CC 110 (TOUCH_MODE_CONTROL)
///
/// Note layout:
/// Button 0 → C,  Button 1 → D,  Button 2 → E,  Button 3 → F
/// Button 4 → G,  Button 5 → A,  Button 6 → B,  Button 7 → C (octave up)
///
/// Major 7 chord intervals (semitones): root (0), major 3rd (4), perfect 5th (7), major 7th (11)


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchMode {
    SingleNote = 0,
    Chord = 1,
}

/// Maps touch button (0-7) to note within an octave.
/// Returns the note offset from the root (0-11 semitones).
pub fn touch_button_to_note(button: u8) -> u8 {
    match button % 8 {
        0 => 0,  // C
        1 => 2,  // D
        2 => 4,  // E
        3 => 5,  // F
        4 => 7,  // G
        5 => 9,  // A
        6 => 11, // B
        7 => 12, // C (octave up)
        _ => 0,
    }
}

/// Major 7 chord intervals (in semitones): root, major 3rd, perfect 5th, major 7th.
const MAJ7_INTERVALS: &[u8] = &[0, 4, 7, 11];

/// Returns the note offsets for a major 7 chord built on the touch button's note.
/// The base note is determined by `touch_button_to_note`.
pub fn touch_button_to_maj7_chord(button: u8) -> &'static [u8] {
    MAJ7_INTERVALS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_notes() {
        assert_eq!(touch_button_to_note(0), 0);  // C
        assert_eq!(touch_button_to_note(1), 2);  // D
        assert_eq!(touch_button_to_note(2), 4);  // E
        assert_eq!(touch_button_to_note(3), 5);  // F
        assert_eq!(touch_button_to_note(4), 7);  // G
        assert_eq!(touch_button_to_note(5), 9);  // A
        assert_eq!(touch_button_to_note(6), 11); // B
        assert_eq!(touch_button_to_note(7), 12); // C (octave)
    }

    #[test]
    fn test_maj7_chord_intervals() {
        let intervals = touch_button_to_maj7_chord(0);
        assert_eq!(intervals, &[0, 4, 7, 11]);
    }
}
