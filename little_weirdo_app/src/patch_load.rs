use little_weirdo::synth::{Synth, patch::PatchError};

pub(crate) fn load_patch(synth: &mut Synth, program: u8) -> Result<(), PatchError> {
    synth.load_patch(program)?;
    crate::routing_control::disable_balance_routing(synth);
    synth.all_note_off();
    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/patch_load_tests.rs"]
mod tests;
