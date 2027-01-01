//! Shared logical key layout for firmware and soundbank generation.

use alloc::string::String;
use serde::{Deserialize, Serialize};

pub const SLOTS_PER_BANK: u8 = 100;
pub const PATCH_BANKS: u8 = 2;
pub const WAVEFORM_BANKS: u8 = 5;
pub const SAMPLE_BANKS: u8 = 2;
pub const SOUNDBANK_SETTINGS_KEY: u32 = 998;
pub const WAVEFORM_NAMES_KEY: u32 = 999;
pub const SOUNDBANK_OFFSET: u32 = 0x006a_0000;
pub const SOUNDBANK_SIZE: u32 = 0x0080_0000;
pub const SOUNDBANK_FORMAT_VERSION: u8 = 1;

/// Metadata stored at `SOUNDBANK_SETTINGS_KEY` in banked soundbank images.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoundBank {
    pub version: u8,
    pub name: String,
    pub amount_of_patches: u16,
    pub amount_of_waveforms: u16,
    pub amount_of_samples: u16,
    /// Spelling is retained for compatibility with the serialized metadata.
    pub amound_of_sampler_patches: u16,
    pub waveform_counts: [u8; WAVEFORM_BANKS as usize],
    pub sample_counts: [u8; SAMPLE_BANKS as usize],
}

impl SoundBank {
    /// Checks the version, patch limit, and waveform and sample counts.
    pub fn is_valid(&self) -> bool {
        self.version == SOUNDBANK_FORMAT_VERSION
            && self.amount_of_patches <= u16::from(PATCH_BANKS) * u16::from(SLOTS_PER_BANK)
            && self
                .waveform_counts
                .iter()
                .all(|count| *count <= SLOTS_PER_BANK)
            && self
                .sample_counts
                .iter()
                .all(|count| *count <= SLOTS_PER_BANK)
            && self.amount_of_waveforms
                == self
                    .waveform_counts
                    .iter()
                    .map(|count| u16::from(*count))
                    .sum::<u16>()
            && self.amount_of_samples
                == self
                    .sample_counts
                    .iter()
                    .map(|count| u16::from(*count))
                    .sum::<u16>()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BankSlot {
    bank: u8,
    slot: u8,
}

impl BankSlot {
    /// Returns `None` if the bank or slot is outside the supplied layout.
    pub fn new(bank: u8, slot: u8, bank_count: u8) -> Option<Self> {
        (bank < bank_count && slot < SLOTS_PER_BANK).then_some(Self { bank, slot })
    }

    pub fn bank(self) -> u8 {
        self.bank
    }

    pub fn slot(self) -> u8 {
        self.slot
    }

    pub fn index(self) -> u16 {
        u16::from(self.bank) * u16::from(SLOTS_PER_BANK) + u16::from(self.slot)
    }
}

pub fn patch_key(bank: u8, slot: u8) -> Option<u32> {
    BankSlot::new(bank, slot, PATCH_BANKS).map(|address| u32::from(address.index()))
}

pub fn waveform_key(bank: u8, slot: u8) -> Option<u32> {
    BankSlot::new(bank, slot, WAVEFORM_BANKS).map(|address| 200 + u32::from(address.index()))
}

pub fn sample_key(bank: u8, slot: u8) -> Option<u32> {
    BankSlot::new(bank, slot, SAMPLE_BANKS).map(|address| 700 + u32::from(address.index()))
}

#[cfg(all(test, not(target_os = "none")))]
mod tests {
    use super::*;
    use little_weirdo::synth::{
        Clockable, Synth,
        control::VoiceGroup,
        data::{
            patches::{BoxedPatch, BoxedPatches},
            waveforms::{BoxedWaveform, BoxedWaveforms},
        },
        patch::{Patch, PatchError},
        sample_voice::{
            BoxedSample, BoxedSamples, DRUM_BASE_NOTE, SampleConfigError, SampleVoice,
            SampleVoiceConfig,
        },
        waveform_oscillator::WaveformOscillator,
    };
    use std::{sync::Arc, vec};

    #[test]
    fn key_ranges_cover_each_bank_without_colliding() {
        assert_eq!(patch_key(0, 0), Some(0));
        assert_eq!(patch_key(1, 99), Some(199));
        assert_eq!(waveform_key(0, 0), Some(200));
        assert_eq!(waveform_key(1, 0), Some(300));
        assert_eq!(waveform_key(4, 99), Some(699));
        assert_eq!(sample_key(0, 0), Some(700));
        assert_eq!(sample_key(1, 99), Some(899));
        assert_eq!(waveform_key(5, 0), None);
        assert_eq!(waveform_key(0, 100), None);
        assert_eq!(patch_key(2, 0), None);
        assert_eq!(sample_key(2, 0), None);
    }

    #[test]
    fn metadata_rejects_bad_version_counts_and_totals() {
        let mut metadata = SoundBank {
            version: SOUNDBANK_FORMAT_VERSION,
            name: "test".into(),
            amount_of_patches: 200,
            amount_of_waveforms: 101,
            amount_of_samples: 1,
            amound_of_sampler_patches: 0,
            waveform_counts: [100, 0, 0, 0, 1],
            sample_counts: [0, 1],
        };
        assert!(metadata.is_valid());
        metadata.amount_of_patches = 201;
        assert!(!metadata.is_valid());
        metadata.amount_of_patches = 200;
        metadata.amount_of_waveforms = 100;
        assert!(!metadata.is_valid());
        metadata.amount_of_waveforms = 101;
        metadata.sample_counts[1] = 101;
        assert!(!metadata.is_valid());
        metadata.sample_counts[1] = 1;
        metadata.version += 1;
        assert!(!metadata.is_valid());
    }

    #[test]
    fn sparse_waveforms_above_255_can_be_selected_in_both_directions() {
        let mut waveforms = BoxedWaveforms::new();
        assert!(waveforms.insert(99, BoxedWaveform::new(&[1, 0])));
        assert!(waveforms.insert(100, BoxedWaveform::new(&[2, 0])));
        assert!(waveforms.insert(499, BoxedWaveform::new(&[3, 0])));
        assert!(!waveforms.insert(499, BoxedWaveform::new(&[4, 0])));
        assert_eq!(waveforms.get(499).unwrap()[0], 3);
        assert_eq!(waveforms.step(99, true), Some(100));
        assert_eq!(waveforms.step(100, true), Some(499));
        assert_eq!(waveforms.step(499, true), Some(99));
        assert_eq!(waveforms.step(99, false), Some(499));
        assert_eq!(waveforms.step(499, false), Some(100));
        assert_eq!(BoxedWaveforms::new().step(0, true), None);
    }

    #[test]
    fn oscillator_plays_banked_slots_above_the_legacy_noise_index() {
        let patch: Patch = serde_json::from_slice(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/src/basic_test.json"
        ))
        .unwrap();
        let mut waveforms = BoxedWaveforms::new();
        assert!(waveforms.insert(255, BoxedWaveform::new(&[2, 0])));
        assert!(waveforms.insert(499, BoxedWaveform::new(&[3, 0])));
        let waveforms = Arc::new(waveforms);
        let mut config = patch.voices[0];
        config.noise = little_weirdo::synth::noise::NoiseKind::None;
        config.grains = false;
        config.soundbank_index = 55;
        let mut oscillator = WaveformOscillator::new(config, 44_100, Arc::clone(&waveforms));
        oscillator.set_waveform_bank(2);
        assert_eq!(oscillator.clock(None), 2);
        config.soundbank_index = 99;
        oscillator.reload(config);
        oscillator.set_waveform_bank(4);
        assert_eq!(oscillator.clock(None), 3);
    }

    #[test]
    fn patch_validation_rejects_empty_slots_in_a_sparse_collection() {
        let mut patch: Patch = serde_json::from_slice(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/src/basic_test.json"
        ))
        .unwrap();
        let mut waveforms = BoxedWaveforms::new();
        assert!(waveforms.insert(0, BoxedWaveform::new(&[1, 0])));
        assert!(waveforms.insert(99, BoxedWaveform::new(&[2, 0])));
        for voice in &mut patch.voices {
            voice.soundbank_index = 0;
        }
        for lfo in &mut patch.lfos {
            lfo.soundbank_index = 0;
        }
        patch.lfos[0].soundbank_index = 1;
        assert!(matches!(
            patch.validate(&BoxedSamples::new(), &waveforms),
            Err(PatchError::UnknownWaveform(1))
        ));
    }

    #[test]
    fn banked_voice_and_fm_settings_survive_patch_round_trip() {
        let mut patch: Patch = serde_json::from_slice(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/src/basic_test.json"
        ))
        .unwrap();
        for voice in &mut patch.voices {
            voice.soundbank_index = 0;
        }
        for lfo in &mut patch.lfos {
            lfo.soundbank_index = 0;
        }
        let mut waveforms = BoxedWaveforms::new();
        assert!(waveforms.insert(0, BoxedWaveform::new(&[1, 0])));
        assert!(waveforms.insert(499, BoxedWaveform::new(&[2, 0])));
        let mut patches = BoxedPatches::new();
        patches.add(BoxedPatch::new(patch));
        let mut synth = Synth::new(44_100, 0, Arc::new(patches), Arc::new(waveforms));
        assert!(synth.control().change_voices_banked(VoiceGroup::All, 4, 99));
        assert!(synth.control().set_fm_enabled(true));
        synth.control().adjust_fm_carrier_waveform(false);
        assert!(synth.control().change_lfo_banked(0, 4, 99, 50));
        let patch = synth.control().get_current_patch();
        assert_eq!(patch.waveform_banks.voices, [4; 8]);
        assert_eq!(patch.waveform_banks.fm_carrier, 4);
        assert_eq!(patch.waveform_banks.lfos[0], 4);
        let mut buf = [0; 512];
        let bytes = postcard::to_slice(&patch, &mut buf).unwrap();
        let restored = Patch::from_postcard(bytes).unwrap();
        assert_eq!(restored.waveform_banks, patch.waveform_banks);
        let mut filesystem = little_weirdo_filesystem::WeirdoFileSystem::new(
            little_weirdo_filesystem::memory_storage::MemoryStorage::new(4096),
            0,
            4096,
        )
        .unwrap();
        filesystem.format().unwrap();
        filesystem.write_key_value(199, b"old patch").unwrap();
        filesystem.replace_key_value(199, bytes).unwrap();
        let mut saved = [0; 512];
        let size = filesystem.read_key_value(199, &mut saved).unwrap() as usize;
        assert_eq!(
            Patch::from_postcard(&saved[..size]).unwrap().waveform_banks,
            patch.waveform_banks
        );
        assert!(synth.control().set_fm_enabled(false));
        assert_eq!(
            synth.control().get_current_patch().waveform_banks.voices,
            [4; 8]
        );
    }

    #[test]
    fn sample_bank_one_can_be_used_without_filling_bank_zero() {
        let mut samples = BoxedSamples::new();
        assert!(samples.insert(199, BoxedSample::new(vec![1, 0, 2, 0])));
        let mut config = SampleVoiceConfig {
            sample_id: 199,
            is_drums: false,
            loop_start: 0,
            loop_end: 0,
            one_shot: true,
            base_key: 60,
        };
        assert!(config.validate(&samples).is_ok());
        config.sample_id = 99;
        assert_eq!(
            config.validate(&samples),
            Err(SampleConfigError::MissingSample(99))
        );
    }

    #[test]
    fn drum_playback_uses_the_configured_sample_bank() {
        let mut samples = BoxedSamples::new();
        assert!(samples.insert(0, BoxedSample::new(vec![1, 0, 1, 0])));
        assert!(samples.insert(100, BoxedSample::new(vec![2, 0, 2, 0])));
        assert!(samples.insert(101, BoxedSample::new(vec![3, 0, 3, 0])));
        let config = SampleVoiceConfig {
            sample_id: 100,
            is_drums: true,
            loop_start: 0,
            loop_end: 0,
            one_shot: true,
            base_key: 60,
        };
        let mut voice = SampleVoice::new(config, Arc::new(samples)).unwrap();
        assert!(voice.set_note(DRUM_BASE_NOTE + 1));
        voice.open_gate();
        assert_eq!(voice.clock(None), 3);
        assert!(!voice.set_note(DRUM_BASE_NOTE + 2));
    }
}
