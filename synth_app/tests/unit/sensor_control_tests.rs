use super::*;

#[test]
fn chord_mode_selection_cycles_through_single_note_and_all_chords() {
    assert_eq!(step_chord_mode(ChordMode::None, true), ChordMode::Major);
    assert_eq!(step_chord_mode(ChordMode::Major, false), ChordMode::None);
    assert_eq!(step_chord_mode(ChordMode::Min7, true), ChordMode::None);
}

#[test]
fn tilt_routes_cycle_in_both_directions() {
    assert_eq!(TiltRoute::Off.step(true), TiltRoute::XFilter);
    assert_eq!(TiltRoute::YPitch.step(true), TiltRoute::Off);
    assert_eq!(TiltRoute::Off.step(false), TiltRoute::YPitch);
    assert_eq!(TiltRoute::XFilter.axis(), Some(0));
    assert_eq!(TiltRoute::YFilter.axis(), Some(1));
    assert_eq!(TiltRoute::Off.axis(), None);
    assert_eq!(TiltRoute::Off.name(), "Off");
    assert_eq!(TiltRoute::XPitch.name(), "X -> Pitch");
    assert!(TiltRoute::XFilter.controls_filter());
    assert!(TiltRoute::YPitch.controls_pitch());
}

#[test]
fn tilt_inputs_map_to_filter_or_pitch_ranges() {
    assert_eq!(normalize_tilt(i16::MIN), 0);
    assert_eq!(normalize_tilt(-1024), 0);
    assert_eq!(normalize_tilt(0), 63);
    assert_eq!(normalize_tilt(1024), 127);
    assert_eq!(normalize_tilt(i16::MAX), 127);
    assert_eq!(pitch_offset(0), -12);
    assert_eq!(pitch_offset(64), 0);
    assert_eq!(pitch_offset(127), 12);
}

#[test]
fn tilt_filter_routes_only_the_selected_axis_when_enabled() {
    assert_eq!(TiltRoute::XFilter.routed_value(true, 0, -1024), Some(0));
    assert_eq!(TiltRoute::XFilter.routed_value(true, 0, 1024), Some(127));
    assert_eq!(TiltRoute::XFilter.routed_value(true, 1, 1024), None);
    assert_eq!(TiltRoute::YFilter.routed_value(true, 1, 0), Some(63));
    assert_eq!(TiltRoute::YFilter.routed_value(false, 1, 0), None);
    assert_eq!(TiltRoute::Off.routed_value(true, 0, 0), None);
}
