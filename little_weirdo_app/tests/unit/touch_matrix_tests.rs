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
