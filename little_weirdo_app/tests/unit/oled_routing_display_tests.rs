use super::{
    INPUT_MIX_BIAS_EVENT_ID, INPUT_MIX_GAIN_EVENT_ID, INPUT_MIX_GAIN_STAGE_EVENT_ID,
    INPUT_MIX_MODE_EVENT_ID, INPUT_MIX_SOURCE_EVENT_ID, INPUT_MIX_STATUS_EVENT_ID,
    InputMixParameters, input_mix_bias_text, input_mix_gain_text, routing_amount_bar,
};

#[test]
fn amount_bar_represents_zero_half_and_full_range() {
    assert_eq!(routing_amount_bar(0), "     ");
    assert_eq!(routing_amount_bar(150), "⣿⣿⣤  ");
    assert_eq!(routing_amount_bar(300), "⣿⣿⣿⣿⣿");
}

#[test]
fn input_mix_reports_only_received_values_and_retains_errors_until_success() {
    let mut state = InputMixParameters::default();
    assert_eq!(
        (state.mode, state.source, state.gain, state.status),
        (None, None, None, None)
    );
    state.update(INPUT_MIX_STATUS_EVENT_ID, 1);
    state.update(INPUT_MIX_MODE_EVENT_ID, 2);
    state.update(INPUT_MIX_SOURCE_EVENT_ID, 1);
    state.update(INPUT_MIX_GAIN_EVENT_ID, 3);
    state.update(INPUT_MIX_GAIN_STAGE_EVENT_ID, 1);
    state.update(INPUT_MIX_BIAS_EVENT_ID, 1750);
    assert_eq!(
        (state.mode, state.source, state.gain, state.status),
        (Some(2), Some(1), Some(3), Some(1))
    );
    assert_eq!((state.gain_stage, state.bias), (Some(1), Some(1750)));
    state.update(INPUT_MIX_BIAS_EVENT_ID, u16::MAX);
    assert_eq!(state.bias, None);
    state.update(INPUT_MIX_MODE_EVENT_ID, u16::MAX);
    state.update(INPUT_MIX_SOURCE_EVENT_ID, u16::MAX);
    state.update(INPUT_MIX_GAIN_EVENT_ID, u16::MAX);
    assert_eq!(
        (state.mode, state.source, state.gain, state.status),
        (None, None, None, Some(1))
    );
    state.update(INPUT_MIX_STATUS_EVENT_ID, 0);
    assert_eq!(state.status, Some(0));
}

#[test]
fn input_gain_formats_half_db_units() {
    assert_eq!(input_mix_gain_text(None), "--");
    assert_eq!(input_mix_gain_text(Some(40)), "20.0 dB");
    assert_eq!(input_mix_gain_text(Some(3)), "1.5 dB");
    assert_eq!(input_mix_gain_text(Some(45)), "22.5 dB");
}

#[test]
fn input_bias_formats_millivolts() {
    assert_eq!(input_mix_bias_text(None), "--");
    assert_eq!(input_mix_bias_text(Some(1250)), "1.25V");
    assert_eq!(input_mix_bias_text(Some(1750)), "1.75V");
    assert_eq!(input_mix_bias_text(Some(3000)), "3.00V");
}
