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
#[path = "../tests/unit/midi_output_tests.rs"]
mod tests;

