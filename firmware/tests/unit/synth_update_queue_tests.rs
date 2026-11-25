use super::*;

#[test]
fn full_queue_retains_patch_and_retries_in_order() {
    for id in 0..50 {
        assert!(
            SYNTH_UPDATES
                .try_send(SynthNotification::Display(Event {
                    event_identifier: 1,
                    id,
                    value: 0,
                }))
                .is_ok()
        );
    }
    let patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    let notification = SynthNotification::PatchLoaded(Box::new(PatchDisplayUpdate {
        patch,
        program: 7,
        local: true,
        codec_revision: 0,
        switch_revisions: [0; 6],
    }));
    let Err(TrySendError::Full(notification)) = SYNTH_UPDATES.try_send(notification) else {
        panic!("patch should be retained when the queue is full");
    };
    let mut pending = Some(notification);
    assert!(!retry_pending(&mut pending));

    assert!(matches!(
        SYNTH_UPDATES.try_receive(),
        Ok(SynthNotification::Display(Event { id: 0, .. }))
    ));
    assert!(retry_pending(&mut pending));
    for id in 1..50 {
        assert!(matches!(
            SYNTH_UPDATES.try_receive(),
            Ok(SynthNotification::Display(event)) if event.id == id
        ));
    }
    assert!(matches!(
        SYNTH_UPDATES.try_receive(),
        Ok(SynthNotification::PatchLoaded(update)) if update.program == 7 && update.local
    ));
}
