use core::sync::atomic::{AtomicU32, Ordering};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use little_weirdo::effects::filter::{FilterConfig, FilterSlope, KindOfFilter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodecFilterConfiguration {
    pub enabled: bool,
    pub cutoff: u16,
    pub resonance: u16,
    pub filter_type: CodecFilterType,
    pub slope: CodecFilterSlope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecFilterType {
    LowPass,
    HighPass,
    BandPass,
    Notch,
    LowShelf,
    HighShelf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecFilterSlope {
    Db12,
    Db24,
}

pub static CODEC_FILTER_SIGNAL: Signal<CriticalSectionRawMutex, CodecFilterConfiguration> =
    Signal::new();
static FILTER_REVISION: AtomicU32 = AtomicU32::new(0);

pub(crate) fn codec_filter_configuration(
    config: FilterConfig,
    cutoff: u16,
) -> CodecFilterConfiguration {
    CodecFilterConfiguration {
        enabled: config.enabled,
        cutoff,
        resonance: config.resonance,
        filter_type: match config.kind_of_filter {
            KindOfFilter::Low => CodecFilterType::LowPass,
            KindOfFilter::High => CodecFilterType::HighPass,
            KindOfFilter::Band => CodecFilterType::BandPass,
            KindOfFilter::Notch => CodecFilterType::Notch,
            KindOfFilter::LowShelf => CodecFilterType::LowShelf,
            KindOfFilter::HighShelf => CodecFilterType::HighShelf,
        },
        slope: match config.slope {
            FilterSlope::Db12 => CodecFilterSlope::Db12,
            FilterSlope::Db24 => CodecFilterSlope::Db24,
        },
    }
}

pub(crate) fn reserve_filter_revision() -> u32 {
    critical_section::with(|_| {
        FILTER_REVISION
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1)
    })
}

pub(crate) fn signal_filter(config: CodecFilterConfiguration) {
    critical_section::with(|_| {
        FILTER_REVISION.fetch_add(1, Ordering::Relaxed);
        CODEC_FILTER_SIGNAL.signal(config);
    });
}

pub(crate) fn signal_filter_if_current(revision: u32, config: CodecFilterConfiguration) {
    critical_section::with(|_| {
        if FILTER_REVISION.load(Ordering::Relaxed) == revision {
            CODEC_FILTER_SIGNAL.signal(config);
        }
    });
}

#[cfg(test)]
#[path = "../tests/unit/codec_filter_update_tests.rs"]
mod tests;

