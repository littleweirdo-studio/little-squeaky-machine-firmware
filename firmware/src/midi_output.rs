use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use midi_msg::{Channel as MidiChannel, ChannelVoiceMsg, ControlChange, MidiMsg};
use usbd_midi::packet::{UsbMidiEventPacket, UsbMidiEventPacketError, cable_number::CableNumber};

use crate::{UART_MIDI_ENABLED, USB_MIDI_ENABLED};

pub(crate) static USB_OUT: Channel<CriticalSectionRawMutex, MidiMsg, 50> = Channel::new();
pub(crate) static UART_OUT: Channel<CriticalSectionRawMutex, MidiMsg, 50> = Channel::new();
pub(crate) static USB_CONNECTED: AtomicBool = AtomicBool::new(false);
pub(crate) static USB_DROPPED: AtomicU32 = AtomicU32::new(0);
pub(crate) static UART_DROPPED: AtomicU32 = AtomicU32::new(0);

pub(crate) fn send_local_note(message: &MidiMsg) {
    send_message(message);
}

fn send_message(message: &MidiMsg) {
    if USB_MIDI_ENABLED.load(Ordering::Acquire)
        && USB_CONNECTED.load(Ordering::Acquire)
        && USB_OUT.try_send(message.clone()).is_err()
    {
        USB_DROPPED.fetch_add(1, Ordering::Relaxed);
    }
    if UART_MIDI_ENABLED.load(Ordering::Acquire) && UART_OUT.try_send(message.clone()).is_err() {
        UART_DROPPED.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PatchValue {
    FilterCutoff(u16),
}

impl PatchValue {
    pub(crate) fn changed_filter_cutoff(local: bool, previous: u16, current: u16) -> Option<Self> {
        (local && previous != current).then_some(Self::FilterCutoff(current))
    }

    fn into_midi(self, channel: MidiChannel) -> MidiMsg {
        let control = match self {
            Self::FilterCutoff(value) => {
                let value =
                    (u32::from(value) * 127 + u32::from(u16::MAX) / 2) / u32::from(u16::MAX);
                ControlChange::SoundControl1(value as u8)
            }
        };
        MidiMsg::ChannelVoice {
            channel,
            msg: ChannelVoiceMsg::ControlChange { control },
        }
    }
}

pub(crate) fn send_patch_value(channel: MidiChannel, value: PatchValue) {
    send_message(&value.into_midi(channel));
}

pub(crate) fn usb_packet(bytes: &[u8]) -> Result<[u8; 4], UsbMidiEventPacketError> {
    if bytes.len() > 3 || bytes.first() == Some(&0xf0) {
        return Err(UsbMidiEventPacketError::InvalidPayloadSize);
    }
    UsbMidiEventPacket::try_from_payload_bytes(CableNumber::Cable0, bytes)
        .map(|packet| packet.to_raw_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use midi_msg::{Channel, ChannelVoiceMsg};

    fn note() -> MidiMsg {
        MidiMsg::ChannelVoice {
            channel: Channel::Ch1,
            msg: ChannelVoiceMsg::NoteOn {
                note: 60,
                velocity: 127,
            },
        }
    }

    #[test]
    fn independent_queues_respect_transport_state_and_overflow() {
        USB_OUT.clear();
        UART_OUT.clear();
        USB_DROPPED.store(0, Ordering::Relaxed);
        UART_DROPPED.store(0, Ordering::Relaxed);
        USB_MIDI_ENABLED.store(true, Ordering::Release);
        UART_MIDI_ENABLED.store(true, Ordering::Release);
        USB_CONNECTED.store(false, Ordering::Release);

        send_local_note(&note());
        assert!(USB_OUT.try_receive().is_err());
        assert_eq!(UART_OUT.try_receive().unwrap(), note());

        USB_CONNECTED.store(true, Ordering::Release);
        send_local_note(&note());
        assert_eq!(USB_OUT.try_receive().unwrap(), note());
        assert_eq!(UART_OUT.try_receive().unwrap(), note());

        send_patch_value(Channel::Ch1, PatchValue::FilterCutoff(32768));
        let usb = USB_OUT.try_receive().unwrap();
        let uart = UART_OUT.try_receive().unwrap();
        assert_eq!(usb.to_midi(), [0xb0, 70, 64]);
        assert_eq!(uart, usb);

        UART_MIDI_ENABLED.store(false, Ordering::Release);
        for _ in 0..51 {
            send_local_note(&note());
        }
        assert_eq!(USB_DROPPED.load(Ordering::Relaxed), 1);
        assert_eq!(UART_DROPPED.load(Ordering::Relaxed), 0);
        assert!(UART_OUT.try_receive().is_err());
        UART_MIDI_ENABLED.store(true, Ordering::Release);
        send_local_note(&note());
        assert_eq!(USB_DROPPED.load(Ordering::Relaxed), 2);
        assert_eq!(UART_OUT.try_receive().unwrap(), note());
        USB_OUT.clear();
        USB_CONNECTED.store(false, Ordering::Release);
        USB_MIDI_ENABLED.store(false, Ordering::Release);
        UART_MIDI_ENABLED.store(false, Ordering::Release);
    }

    #[test]
    fn encodes_usb_midi_event_packets_and_rejects_sysex() {
        assert_eq!(usb_packet(&[0x90, 60, 127]), Ok([0x09, 0x90, 60, 127]));
        assert_eq!(usb_packet(&[0x81, 60, 0]), Ok([0x08, 0x81, 60, 0]));
        assert_eq!(usb_packet(&[0xc0, 7]), Ok([0x0c, 0xc0, 7, 0]));
        assert!(usb_packet(&[0x90, 60]).is_err());
        assert!(usb_packet(&[0xf0, 1, 2, 0xf7]).is_err());
        assert!(usb_packet(&[0xf0, 0xf7]).is_err());
    }

    #[test]
    fn cutoff_changes_report_absolute_patch_values_only_for_local_changes() {
        assert_eq!(PatchValue::changed_filter_cutoff(false, 10, 500), None);
        assert_eq!(PatchValue::changed_filter_cutoff(true, 500, 500), None);
        for (value, midi) in [(0, 0), (32768, 64), (u16::MAX, 127)] {
            let previous = if value == 0 { 1 } else { value - 1 };
            let change = PatchValue::changed_filter_cutoff(true, previous, value).unwrap();
            let message = change.into_midi(Channel::Ch1);
            assert_eq!(message.to_midi(), [0xb0, 70, midi]);
            assert_eq!(usb_packet(&message.to_midi()), Ok([0x0b, 0xb0, 70, midi]));
        }
    }
}
