use alloc::boxed::Box;
use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    channel::{Channel, TrySendError},
};
use little_weirdo::synth::patch::Patch;
use little_weirdo_gui::Event;

pub(crate) enum SynthNotification {
    Display(Event),
    PatchLoaded(Box<PatchDisplayUpdate>),
}

pub(crate) struct PatchDisplayUpdate {
    pub patch: Patch,
    pub program: u8,
    pub local: bool,
    pub codec_revision: u32,
    pub switch_revisions: [u32; 6],
}

pub(crate) static SYNTH_UPDATES: Channel<CriticalSectionRawMutex, SynthNotification, 50> =
    Channel::new();

pub(crate) fn retry_pending(pending: &mut Option<SynthNotification>) -> bool {
    if let Some(notification) = pending.take() {
        if let Err(TrySendError::Full(notification)) = SYNTH_UPDATES.try_send(notification) {
            *pending = Some(notification);
        }
    }
    pending.is_none()
}

#[cfg(test)]
#[path = "../tests/unit/synth_update_queue_tests.rs"]
mod tests;
