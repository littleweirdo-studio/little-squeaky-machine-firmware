use little_weirdo::synth::Synth;

const MAX_DIGITAL_GAIN: u16 = 300;

pub(crate) fn adjust_digital_gain(synth: &mut Synth, clockwise: bool) {
    let current = synth
        .control()
        .get_current_patch()
        .digital_gain
        .min(MAX_DIGITAL_GAIN);
    let next = if clockwise {
        current.saturating_add(1).min(MAX_DIGITAL_GAIN)
    } else {
        current.saturating_sub(1)
    };
    synth.control().set_digital_gain(next);
}

#[cfg(test)]
#[path = "../tests/unit/mix_control_tests.rs"]
mod tests;
