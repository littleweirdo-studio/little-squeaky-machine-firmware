use super::*;

#[test]
fn encoder_traverses_the_entire_valid_register_range() {
    let mut value = INITIAL_DAC_VOLUME;
    for expected in INITIAL_DAC_VOLUME + 1..=u8::MAX {
        value = step_dac_volume(value, false);
        assert_eq!(value, expected);
    }
    assert_eq!(step_dac_volume(value, false), u8::MAX);
    for expected in (INITIAL_DAC_VOLUME..u8::MAX).rev() {
        value = step_dac_volume(value, true);
        assert_eq!(value, expected);
    }
    assert_eq!(step_dac_volume(value, true), INITIAL_DAC_VOLUME);
}

#[test]
fn display_distinguishes_full_volume_and_muted_values() {
    assert_eq!(dac_volume_percentage(0x3c), 100);
    assert_eq!(dac_volume_percentage(0xf0), 7);
    assert_eq!(dac_volume_percentage(0xfb), 1);
    for value in 0xfc..=0xff {
        assert_eq!(dac_volume_percentage(value), 0);
    }
}
