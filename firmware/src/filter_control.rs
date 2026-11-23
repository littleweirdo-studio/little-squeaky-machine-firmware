use little_weirdo::synth::Synth;

const CUTOFF_ENCODER_STEPS: u8 = 4;

pub(crate) fn adjust_cutoff(synth: &mut Synth, clockwise: bool, local: bool) {
    let steps = if local { CUTOFF_ENCODER_STEPS } else { 1 };
    for _ in 0..steps {
        synth.control().adjust_filter_cutoff(clockwise);
    }
}

pub(crate) fn set_tilt_cutoff(synth: &mut Synth, value: u8) {
    synth.control().change_cutoff(value);
}

pub(crate) fn cycle_slope(synth: &mut Synth) {
    synth.control().cycle_filter_slope();
}

#[cfg(test)]
#[path = "../tests/unit/filter_control_tests.rs"]
mod tests;
