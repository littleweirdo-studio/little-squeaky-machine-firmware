use super::lfo_time_text;

#[test]
fn cycle_time_is_shown_in_seconds_and_zero_is_off() {
    assert_eq!(lfo_time_text(None), "--");
    assert_eq!(lfo_time_text(Some(0)), "Off");
    assert_eq!(lfo_time_text(Some(1)), "0.01s");
    assert_eq!(lfo_time_text(Some(150)), "1.50s");
    assert_eq!(lfo_time_text(Some(u16::MAX)), "655.35s");
}
