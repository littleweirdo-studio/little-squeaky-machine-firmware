use super::interpolate_filter_control;

#[test]
fn filter_ramp_interpolates_in_both_directions() {
    assert_eq!(interpolate_filter_control(0, 800, 1), 100);
    assert_eq!(interpolate_filter_control(0, 800, 8), 800);
    assert_eq!(interpolate_filter_control(800, 0, 1), 700);
    assert_eq!(interpolate_filter_control(800, 0, 8), 0);
}
