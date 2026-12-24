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

#[test]
fn input_mix_encoders_send_steps_in_both_directions() {
    for clockwise in [false, true] {
        assert_eq!(
            input_mix_rotation(0, clockwise),
            Some(CodecEvent::StepInputMode(clockwise))
        );
        assert_eq!(
            input_mix_rotation(1, clockwise),
            Some(CodecEvent::StepInputSource(clockwise))
        );
        assert_eq!(
            input_mix_rotation(2, clockwise),
            Some(CodecEvent::StepInputGain(clockwise))
        );
        assert_eq!(
            input_mix_rotation(3, clockwise),
            Some(CodecEvent::StepMicrophoneBias(clockwise))
        );
        assert_eq!(input_mix_rotation(4, clockwise), None);
    }
}

#[test]
fn input_mix_is_a_separate_menu_option() {
    assert_ne!(INPUT_MIX_MENU_OPTION_INDEX, MIX_MENU_OPTION_INDEX);
    assert_ne!(INPUT_MIX_MENU_OPTION_INDEX, NOISE_GATE_MENU_OPTION_INDEX);
    assert!(matches!(
        GUI_MENU_OPTIONS[INPUT_MIX_MENU_OPTION_INDEX],
        GuiMenuOption::InputMix
    ));
    assert!(matches!(
        GUI_MENU_OPTIONS[NOISE_GATE_MENU_OPTION_INDEX],
        GuiMenuOption::NoiseGate
    ));
}
