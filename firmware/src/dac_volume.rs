pub const INITIAL_DAC_VOLUME: u8 = 0x3c;
const MUTED_DAC_VOLUME: u8 = 0xfc;

pub fn step_dac_volume(value: u8, clockwise: bool) -> u8 {
    let value = value.max(INITIAL_DAC_VOLUME);
    if clockwise {
        value.saturating_sub(1).max(INITIAL_DAC_VOLUME)
    } else {
        value.saturating_add(1)
    }
}

pub fn dac_volume_percentage(value: u8) -> u8 {
    if value >= MUTED_DAC_VOLUME {
        0
    } else {
        let attenuation = u16::from(value.max(INITIAL_DAC_VOLUME) - INITIAL_DAC_VOLUME);
        let range = u16::from(MUTED_DAC_VOLUME - INITIAL_DAC_VOLUME);
        (100 - attenuation * 100 / range) as u8
    }
}

#[cfg(test)]
mod tests {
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
}
