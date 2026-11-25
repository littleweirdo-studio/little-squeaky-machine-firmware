use super::{
    CODEC_FILTER_SIGNAL, CodecFilterConfiguration, CodecFilterSlope, CodecFilterType,
    reserve_filter_revision, signal_filter, signal_filter_if_current,
};

fn filter(cutoff: u16) -> CodecFilterConfiguration {
    CodecFilterConfiguration {
        enabled: true,
        cutoff,
        resonance: 0,
        filter_type: CodecFilterType::LowPass,
        slope: CodecFilterSlope::Db12,
    }
}

#[test]
fn delayed_patch_cannot_overwrite_a_newer_filter_update() {
    let revision = reserve_filter_revision();
    signal_filter_if_current(revision, filter(100));
    assert_eq!(CODEC_FILTER_SIGNAL.try_take(), Some(filter(100)));

    let revision = reserve_filter_revision();
    signal_filter(filter(200));
    signal_filter_if_current(revision, filter(100));
    assert_eq!(CODEC_FILTER_SIGNAL.try_take(), Some(filter(200)));
}
