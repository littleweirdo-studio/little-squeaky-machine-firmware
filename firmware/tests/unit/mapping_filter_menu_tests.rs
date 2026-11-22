use super::*;

#[test]
fn fourth_encoder_selects_the_filter_source() {
    let event = |value| Event {
        event_identifier: 0,
        id: 3,
        value,
    };

    assert_eq!(
        handle_filter_submenu(&event(encoder::ENCODER_CLOCKWISE)),
        Some((FILTER_SOURCE_CONTROL, 1))
    );
    assert_eq!(
        handle_filter_submenu(&event(0)),
        Some((FILTER_SOURCE_CONTROL, 0))
    );
}

#[test]
fn main_menu_encoders_adjust_cutoff_and_resonance() {
    let event = |id, value| Event {
        event_identifier: 0,
        id,
        value,
    };

    assert_eq!(
        handle_main_menu_filter(&event(1, encoder::ENCODER_CLOCKWISE)),
        Some((FILTER_CUTOFF_CONTROL, 1))
    );
    assert_eq!(
        handle_main_menu_filter(&event(2, 0)),
        Some((FILTER_RESONANCE_CONTROL, 0))
    );
    assert_eq!(handle_main_menu_filter(&event(0, 0)), None);
    assert_eq!(handle_main_menu_filter(&event(3, 0)), None);
}
