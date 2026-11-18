use midi_msg::ControlChange;

pub(crate) fn normalize_control(control: ControlChange, local: bool) -> ControlChange {
    match control {
        ControlChange::CC { control: 70, value } if !local => ControlChange::SoundControl1(value),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use midi_msg::{ChannelVoiceMsg, MidiMsg, ReceiverContext};

    #[test]
    fn received_cc70_is_decoded_as_cutoff() {
        for value in [0, 64, 127] {
            let (message, _) = MidiMsg::from_midi_with_context_no_extensions(
                &[0xb0, 70, value],
                &mut ReceiverContext::new(),
            )
            .unwrap();
            let MidiMsg::ChannelVoice {
                msg: ChannelVoiceMsg::ControlChange { control },
                ..
            } = message
            else {
                panic!("expected a control change");
            };
            assert_eq!(
                normalize_control(control, false),
                ControlChange::SoundControl1(value)
            );
        }
    }

    #[test]
    fn local_cc70_and_other_received_ccs_are_not_reinterpreted() {
        let lfo = ControlChange::CC {
            control: 70,
            value: 1,
        };
        assert_eq!(normalize_control(lfo.clone(), true), lfo);
        let other = ControlChange::CC {
            control: 71,
            value: 64,
        };
        assert_eq!(normalize_control(other.clone(), false), other);
    }
}
