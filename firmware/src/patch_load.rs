use little_weirdo::synth::Synth;

pub(crate) fn load_patch(synth: &mut Synth, program: u8) {
    synth.all_note_off();
    synth.load_patch(program);
}

#[cfg(test)]
#[path = "../tests/unit/patch_load_tests.rs"]
mod tests;
