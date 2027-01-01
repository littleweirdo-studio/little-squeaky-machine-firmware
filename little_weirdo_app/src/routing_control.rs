use little_weirdo::synth::Synth;

pub(crate) fn adjust_filter_amount(synth: &mut Synth, clockwise: bool) {
    let current = synth.control().lfo_filter_amount();
    let next = if clockwise {
        current.saturating_add(1).min(100)
    } else {
        current.saturating_sub(1)
    };
    synth.control().set_lfo_filter_amount(next);
}

pub(crate) fn disable_balance_routing(synth: &mut Synth) {
    let routing = synth.control().get_current_patch().routering_config;
    synth.control().set_lfo_routing(
        routing.lfo_to_filter,
        routing.lfo_to_freq,
        routing.lfo_to_freq_amount,
        -1,
    );
}

#[cfg(test)]
#[path = "../tests/unit/routing_control_tests.rs"]
mod tests;