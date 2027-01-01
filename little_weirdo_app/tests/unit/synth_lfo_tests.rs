use super::{
    LFO_STATUS_CONTROL, LFO1_TIME_CONTROL, LFO1_WAVEFORM_CONTROL, LFO2_TIME_CONTROL,
    LFO2_WAVEFORM_CONTROL, LFO3_TIME_CONTROL, LFO3_WAVEFORM_CONTROL, LFO4_TIME_CONTROL,
    LFO4_WAVEFORM_CONTROL, lfo_control_index, step_lfo_time, step_lfo_waveform,
};

#[test]
fn controls_target_the_correct_lfo_and_parameter() {
    for (index, control) in [
        LFO1_WAVEFORM_CONTROL,
        LFO1_TIME_CONTROL,
        LFO2_WAVEFORM_CONTROL,
        LFO2_TIME_CONTROL,
        LFO3_WAVEFORM_CONTROL,
        LFO3_TIME_CONTROL,
        LFO4_WAVEFORM_CONTROL,
        LFO4_TIME_CONTROL,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(lfo_control_index(control), Some(index as u8));
    }
    assert_eq!(lfo_control_index(LFO_STATUS_CONTROL), None);
}

#[test]
fn cycle_time_steps_and_saturates_at_both_ends() {
    assert_eq!(step_lfo_time(0, false), 0);
    assert_eq!(step_lfo_time(0, true), 1);
    assert_eq!(step_lfo_time(500, true), 501);
    assert_eq!(step_lfo_time(u16::MAX, true), u16::MAX);
    assert_eq!(step_lfo_time(u16::MAX, false), u16::MAX - 1);
}

#[test]
fn waveform_selection_wraps_and_handles_empty_soundbanks() {
    assert_eq!(step_lfo_waveform(0, 0, true), None);
    assert_eq!(step_lfo_waveform(0, 3, false), Some(2));
    assert_eq!(step_lfo_waveform(2, 3, true), Some(0));
    assert_eq!(step_lfo_waveform(255, 256, true), Some(0));
    assert_eq!(step_lfo_waveform(0, 256, false), Some(255));
}
