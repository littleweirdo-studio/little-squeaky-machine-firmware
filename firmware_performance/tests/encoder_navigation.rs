#[path = "../src/encoder_navigation.rs"]
mod encoder_navigation;

use encoder_navigation::{EncoderNavigation, scroll};

#[test]
fn follows_both_encoder_directions_and_ignores_bounce() {
    let mut encoder = EncoderNavigation::new(true, true);
    assert_eq!(encoder.update(false, true), None);
    assert_eq!(encoder.update(true, true), None);
    assert_eq!(encoder.update(false, true), None);
    assert_eq!(encoder.update(false, false), None);
    assert_eq!(encoder.update(true, false), Some(true));
    assert_eq!(encoder.update(false, false), None);
    assert_eq!(encoder.update(false, true), None);
    assert_eq!(encoder.update(true, true), Some(false));
}

#[test]
fn scrolling_stops_at_both_ends() {
    assert_eq!(scroll(0, 3, false), 0);
    assert_eq!(scroll(0, 3, true), 1);
    assert_eq!(scroll(2, 3, true), 2);
    assert_eq!(scroll(2, 3, false), 1);
}
