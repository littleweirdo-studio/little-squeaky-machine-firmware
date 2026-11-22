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
#[path = "../tests/unit/dac_volume_tests.rs"]
mod tests;
