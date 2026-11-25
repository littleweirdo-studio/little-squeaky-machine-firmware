use midi_msg::ControlChange;

pub(crate) fn normalize_control(control: ControlChange, local: bool) -> ControlChange {
    match control {
        ControlChange::CC { control: 70, value } if !local => ControlChange::SoundControl1(value),
        other => other,
    }
}

#[cfg(test)]
#[path = "../tests/unit/midi_input_tests.rs"]
mod tests;
