use little_weirdo::{
    effects::filter::FilterSlope,
    synth::{Synth, patch::Patch},
};

const CUTOFF_ENCODER_STEPS: u8 = 4;

pub(crate) fn adjust_cutoff(synth: &mut Synth, clockwise: bool, local: bool) {
    let steps = if local { CUTOFF_ENCODER_STEPS } else { 1 };
    for _ in 0..steps {
        synth.control().adjust_filter_cutoff(clockwise);
    }
}

fn needs_internal_slope_fallback(external: bool, slope: FilterSlope) -> bool {
    !external && matches!(slope, FilterSlope::Db24)
}

pub(crate) fn normalize_patch_slope(patch: &mut Patch) {
    if needs_internal_slope_fallback(patch.external_filter, patch.filter_config.slope) {
        patch.filter_config.slope = FilterSlope::Db12;
    }
}

pub(crate) fn normalize_slope(synth: &mut Synth, external: bool) -> bool {
    if needs_internal_slope_fallback(external, synth.control().filter_slope()) {
        synth.control().cycle_filter_slope();
        return true;
    }
    false
}

pub(crate) fn cycle_slope(synth: &mut Synth, external: bool) -> bool {
    if external {
        synth.control().cycle_filter_slope();
        true
    } else {
        false
    }
}

#[cfg(test)]
#[path = "../tests/unit/filter_control_tests.rs"]
mod tests;
