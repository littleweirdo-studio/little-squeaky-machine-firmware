use super::*;

#[test]
fn encoders_target_the_selected_lfo_pair() {
    assert_eq!(
        (0..4)
            .map(|id| lfo_menu_control(0, id))
            .collect::<alloc::vec::Vec<_>>(),
        [
            Some(LFO1_WAVEFORM_CONTROL),
            Some(LFO1_TIME_CONTROL),
            Some(LFO2_WAVEFORM_CONTROL),
            Some(LFO2_TIME_CONTROL),
        ]
    );
    assert_eq!(
        (0..4)
            .map(|id| lfo_menu_control(1, id))
            .collect::<alloc::vec::Vec<_>>(),
        [
            Some(LFO3_WAVEFORM_CONTROL),
            Some(LFO3_TIME_CONTROL),
            Some(LFO4_WAVEFORM_CONTROL),
            Some(LFO4_TIME_CONTROL),
        ]
    );
    assert_eq!(lfo_menu_control(2, 0), None);
    assert_eq!(lfo_menu_control(1, 4), None);
}
