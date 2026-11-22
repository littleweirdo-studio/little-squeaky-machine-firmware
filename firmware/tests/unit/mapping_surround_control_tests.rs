use super::*;

#[test]
fn surround_depth_stays_between_one_and_seven() {
    assert_eq!(step_surround_depth(1, false), 1);
    assert_eq!(step_surround_depth(1, true), 2);
    assert_eq!(step_surround_depth(7, true), 7);
    assert_eq!(step_surround_depth(7, false), 6);
    assert_eq!(step_surround_depth(0, true), 2);
    assert_eq!(step_surround_depth(8, false), 6);
}
