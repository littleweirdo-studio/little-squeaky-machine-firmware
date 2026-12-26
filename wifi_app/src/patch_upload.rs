use alloc::vec;
use esp_bootloader_esp_idf::partitions::{FlashStorage, PartitionEntry};
use little_weirdo::synth::{
    data::waveforms::{BoxedWaveform, BoxedWaveforms},
    noise::NoiseKind,
    patch::{Patch, SoundSource},
    sample_voice::{BoxedSample, BoxedSamples},
};

use crate::{
    soundbank::{self, BLOCK, HEADER, SECTOR},
    soundbank_layout::{SOUNDBANK_SETTINGS_KEY, SoundBank},
};

pub const MAX_JSON: usize = 16 * 1024;
const PATCH_LIMIT: usize = 200;

struct Inventory {
    settings: Option<(SoundBank, u32)>,
    patches: [bool; PATCH_LIMIT],
    waveforms: [bool; 500],
    samples: [Option<u32>; 200],
    empty_offset: Option<u32>,
    matching_orphan: bool,
}

impl Inventory {
    fn new() -> Self {
        Self {
            settings: None,
            patches: [false; PATCH_LIMIT],
            waveforms: [false; 500],
            samples: [None; 200],
            empty_offset: None,
            matching_orphan: false,
        }
    }

    fn inspect(
        &mut self,
        block: &[u8],
        offset: u32,
        slot: u8,
        patch: &[u8],
    ) -> Result<bool, &'static str> {
        match block[0] {
            b'E' => {
                self.empty_offset = Some(offset);
                return Ok(false);
            }
            b'O' => {}
            _ => return Err("invalid soundbank block status"),
        }
        let key = u32::from_le_bytes([block[1], block[2], block[3], block[4]]);
        let length = usize::from(u16::from_le_bytes([block[5], block[6]]));
        if length > BLOCK - HEADER {
            return Err("invalid soundbank block length");
        }
        let total = u32::from_le_bytes([block[11], block[12], block[13], block[14]]);
        match key {
            0..=199 => {
                let index = key as usize;
                if self.patches[index] {
                    return Err("duplicate patch entry");
                }
                self.patches[index] = true;
                if key == u32::from(slot) {
                    let mut existing = [0; 512];
                    let length = soundbank::block_value(block, key, &mut existing)?
                        .ok_or("missing patch entry")?;
                    self.matching_orphan = existing[..length] == *patch;
                }
            }
            200..=699 => {
                let index = (key - 200) as usize;
                if self.waveforms[index] {
                    return Err("duplicate waveform entry");
                }
                let next = u32::from_le_bytes([block[7], block[8], block[9], block[10]]);
                if total != soundbank::WAVEFORM_BYTES as u32
                    || length != soundbank::WAVEFORM_BYTES
                    || next != 0xffff
                {
                    return Err("invalid waveform entry");
                }
                self.waveforms[index] = true;
            }
            700..=899 => {
                let index = (key - 700) as usize;
                if self.samples[index].replace(total).is_some() {
                    return Err("duplicate sample entry");
                }
            }
            SOUNDBANK_SETTINGS_KEY => {
                if self.settings.is_some() {
                    return Err("duplicate soundbank settings");
                }
                let mut bytes = [0; 512];
                let length = soundbank::block_value(block, key, &mut bytes)?
                    .ok_or("missing soundbank settings")?;
                let (settings, remaining): (SoundBank, _) =
                    postcard::take_from_bytes(&bytes[..length])
                        .map_err(|_| "invalid soundbank settings")?;
                if !remaining.is_empty() || !settings.is_valid() {
                    return Err("invalid soundbank settings");
                }
                self.settings = Some((settings, offset));
            }
            _ => {}
        }
        Ok(true)
    }
}

fn validate_patch(
    patch: &Patch,
    settings: &SoundBank,
    inventory: &Inventory,
) -> Result<(), &'static str> {
    // Check real references before normalizing them to small stand-ins, so synth validation
    // does not need the complete audio banks in the Wi-Fi heap.
    let mut check = patch.clone();
    let mut waveforms = BoxedWaveforms::new();
    let mut samples = BoxedSamples::new();
    match patch.source {
        SoundSource::Oscillators => {
            let exists = |bank: u8, slot: u8| {
                let bank = usize::from(bank);
                let slot = usize::from(slot);
                bank < settings.waveform_counts.len()
                    && slot < usize::from(settings.waveform_counts[bank])
                    && inventory.waveforms[bank * 100 + slot]
            };
            for (index, voice) in patch.voices.iter().enumerate() {
                if voice.noise == NoiseKind::None {
                    let bank = patch.waveform_banks.voices[index];
                    if voice.soundbank_index != 255 && !exists(bank, voice.soundbank_index) {
                        return Err("patch references a missing waveform");
                    }
                    if voice.grains
                        && voice
                            .grains_seq
                            .iter()
                            .any(|&slot| slot != 255 && !exists(bank, slot))
                    {
                        return Err("patch references a missing waveform");
                    }
                }
            }
            for (index, lfo) in patch.lfos.iter().enumerate() {
                if !exists(patch.waveform_banks.lfos[index], lfo.soundbank_index) {
                    return Err("patch references a missing waveform");
                }
            }
            if patch.fm_config.enabled
                && (!exists(
                    patch.waveform_banks.fm_carrier,
                    patch.fm_config.carrier_waveform,
                ) || !exists(
                    patch.waveform_banks.fm_modulator,
                    patch.fm_config.modulator_waveform,
                ))
            {
                return Err("patch references a missing waveform");
            }
            for voice in &mut check.voices {
                if voice.soundbank_index != 255 {
                    voice.soundbank_index = 0;
                }
                for slot in &mut voice.grains_seq {
                    if *slot != 255 {
                        *slot = 0;
                    }
                }
            }
            for lfo in &mut check.lfos {
                lfo.soundbank_index = 0;
            }
            check.fm_config.carrier_waveform = 0;
            check.fm_config.modulator_waveform = 0;
            check.waveform_banks = Default::default();
            waveforms.add(BoxedWaveform::new(&[]));
        }
        SoundSource::Samples(mut config) => {
            let index = usize::from(config.sample_id);
            let bank = index / 100;
            let slot = index % 100;
            if bank >= settings.sample_counts.len()
                || slot >= usize::from(settings.sample_counts[bank])
            {
                return Err("patch references a missing sample");
            }
            let length = inventory.samples[index].ok_or("patch references a missing sample")?;
            if length < 2 || length % 2 != 0 {
                return Err("invalid sample length");
            }
            if !config.one_shot {
                let end = if config.loop_end == 0 {
                    config.loop_start
                } else {
                    config.loop_end
                };
                if config.loop_start >= end || end > length / 2 {
                    return Err("invalid sample loop");
                }
                config.loop_start = 0;
                config.loop_end = 1;
            }
            if !samples.insert(config.sample_id, BoxedSample::new(vec![0, 0])) {
                return Err("invalid sample");
            }
            check.source = SoundSource::Samples(config);
        }
    }
    check
        .validate(&samples, &waveforms)
        .map_err(|_| "invalid patch settings")
}

pub async fn insert(
    flash: &mut FlashStorage<'_>,
    partition: PartitionEntry,
    slot: u8,
    json: &[u8],
) -> Result<(), &'static str> {
    let patch: Patch = serde_json::from_slice(json).map_err(|_| "invalid patch JSON")?;
    let mut patch_buffer = [0; 512];
    let encoded = postcard::to_slice(&patch, &mut patch_buffer)
        .map_err(|_| "patch exceeds the 512-byte soundbank limit")?;
    let mut inventory = Inventory::new();
    let mut sector = [0u8; SECTOR];
    {
        let mut region = partition.as_auto_flash_region(flash);
        'scan: for offset in (0..soundbank::SIZE).step_by(SECTOR) {
            region
                .read(offset, &mut sector)
                .map_err(|_| "soundbank read failed")?;
            for (index, block) in sector.chunks_exact(BLOCK).enumerate() {
                if !inventory.inspect(block, offset + (index * BLOCK) as u32, slot, encoded)? {
                    break 'scan;
                }
            }
            embassy_futures::yield_now().await;
        }
    }
    let (mut settings, settings_offset) = inventory
        .settings
        .take()
        .ok_or("missing soundbank settings")?;
    if usize::from(settings.amount_of_patches) >= PATCH_LIMIT {
        return Err("all patch slots are full");
    }
    if u16::from(slot) != settings.amount_of_patches {
        return Err("slot is not the next empty patch slot; refresh the page");
    }
    if inventory.patches[..usize::from(slot)]
        .iter()
        .any(|present| !present)
    {
        return Err("soundbank has missing patch entries");
    }
    if inventory.patches[usize::from(slot)] && !inventory.matching_orphan {
        return Err(
            "an incomplete previous upload occupies this slot; restore a backup or retry the same patch",
        );
    }
    if inventory.patches[usize::from(slot) + 1..]
        .iter()
        .any(|present| *present)
    {
        return Err("soundbank has unexpected patch entries");
    }
    validate_patch(&patch, &settings, &inventory)?;
    settings.amount_of_patches += 1;
    let mut settings_buffer = [0; 512];
    let settings_bytes = postcard::to_slice(&settings, &mut settings_buffer)
        .map_err(|_| "soundbank settings exceed the size limit")?;

    if !inventory.patches[usize::from(slot)] {
        let offset = inventory
            .empty_offset
            .ok_or("soundbank has no free blocks")?;
        let sector_offset = offset / SECTOR as u32 * SECTOR as u32;
        partition
            .as_auto_flash_region(flash)
            .read(sector_offset, &mut sector)
            .map_err(|_| "soundbank read failed")?;
        let start = (offset - sector_offset) as usize;
        let block = &mut sector[start..start + BLOCK];
        block.fill(0xff);
        block[0] = b'O';
        block[1..5].copy_from_slice(&u32::from(slot).to_le_bytes());
        block[5..7].copy_from_slice(&(encoded.len() as u16).to_le_bytes());
        block[7..11].copy_from_slice(&0xffffu32.to_le_bytes());
        block[11..15].copy_from_slice(&(encoded.len() as u32).to_le_bytes());
        block[HEADER..HEADER + encoded.len()].copy_from_slice(encoded);
        soundbank::write_sector(flash, partition, sector_offset, &mut sector)?;
    }
    let sector_offset = settings_offset / SECTOR as u32 * SECTOR as u32;
    partition
        .as_auto_flash_region(flash)
        .read(sector_offset, &mut sector)
        .map_err(|_| "soundbank read failed")?;
    let start = (settings_offset - sector_offset) as usize;
    let block = &mut sector[start..start + BLOCK];
    block[5..7].copy_from_slice(&(settings_bytes.len() as u16).to_le_bytes());
    block[11..15].copy_from_slice(&(settings_bytes.len() as u32).to_le_bytes());
    block[HEADER..HEADER + settings_bytes.len()].copy_from_slice(settings_bytes);
    soundbank::write_sector(flash, partition, sector_offset, &mut sector)?;
    Ok(())
}

#[cfg(all(test, not(target_os = "none")))]
mod tests {
    use super::*;
    use esp_bootloader_esp_idf::partitions::{PARTITION_TABLE_MAX_LEN, read_partition_table};

    fn block(key: u32, bytes: &[u8]) -> [u8; BLOCK] {
        let mut block = [0xff; BLOCK];
        block[0] = b'O';
        block[1..5].copy_from_slice(&key.to_le_bytes());
        block[5..7].copy_from_slice(&(bytes.len() as u16).to_le_bytes());
        block[7..11].copy_from_slice(&0xffffu32.to_le_bytes());
        block[11..15].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        block[HEADER..HEADER + bytes.len()].copy_from_slice(bytes);
        block
    }

    #[test]
    fn upload_appends_patch_and_updates_metadata_without_changing_neighbors() {
        let mut flash = FlashStorage::new();
        let mut table = [0xff; PARTITION_TABLE_MAX_LEN];
        table[..32].fill(0);
        table[..2].copy_from_slice(&0x50aau16.to_le_bytes());
        table[2] = 1;
        table[3] = 6;
        table[4..8].copy_from_slice(&0x10000u32.to_le_bytes());
        table[8..12].copy_from_slice(&12288u32.to_le_bytes());
        table[12..21].copy_from_slice(b"soundbank");
        flash.write(0x8000, &table).unwrap();
        let mut table_buffer = [0; PARTITION_TABLE_MAX_LEN];
        let table = read_partition_table(&mut flash, &mut table_buffer).unwrap();
        let partition = table.iter().next().unwrap();

        let mut patch = Patch::from_postcard(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp"
        ))
        .unwrap();
        for voice in &mut patch.voices {
            voice.soundbank_index = 0;
            voice.grains = false;
        }
        for lfo in &mut patch.lfos {
            lfo.soundbank_index = 0;
        }
        patch.waveform_banks = Default::default();
        patch.fm_config.enabled = false;
        let json = serde_json::to_vec(&patch).unwrap();
        let mut patch_bytes = [0; 512];
        let patch_bytes = postcard::to_slice(&patch, &mut patch_bytes).unwrap();
        let settings = SoundBank {
            version: 1,
            name: "test".into(),
            amount_of_patches: 1,
            amount_of_waveforms: 1,
            amount_of_samples: 0,
            amound_of_sampler_patches: 0,
            waveform_counts: [1, 0, 0, 0, 0],
            sample_counts: [0, 0],
        };
        let mut settings_buffer = [0; 512];
        let settings_bytes = postcard::to_slice(&settings, &mut settings_buffer).unwrap();
        let existing_patch = block(0, patch_bytes);
        let waveform = block(200, &[0; soundbank::WAVEFORM_BYTES]);
        let settings_block = block(SOUNDBANK_SETTINGS_KEY, settings_bytes);
        let mut empty = [0xff; BLOCK];
        empty[0] = b'E';
        flash.write(0x10000, &existing_patch).unwrap();
        flash.write(0x10800, &waveform).unwrap();
        flash.write(0x11000, &settings_block).unwrap();
        flash.write(0x11800, &empty).unwrap();
        flash.write(0x12000, &empty).unwrap();

        assert!(embassy_futures::block_on(insert(&mut flash, partition, 2, &json)).is_err());
        assert!(embassy_futures::block_on(insert(&mut flash, partition, 1, b"{}")).is_err());
        embassy_futures::block_on(insert(&mut flash, partition, 1, &json)).unwrap();

        let mut readback = [0; BLOCK];
        flash.read(0x10000, &mut readback).unwrap();
        assert_eq!(readback, existing_patch);
        flash.read(0x10800, &mut readback).unwrap();
        assert_eq!(readback, waveform);
        flash.read(0x11800, &mut readback).unwrap();
        let mut actual = [0; 512];
        let length = soundbank::block_value(&readback, 1, &mut actual)
            .unwrap()
            .unwrap();
        assert_eq!(&actual[..length], patch_bytes);
        flash.read(0x11000, &mut readback).unwrap();
        let length = soundbank::block_value(&readback, SOUNDBANK_SETTINGS_KEY, &mut actual)
            .unwrap()
            .unwrap();
        let updated: SoundBank = postcard::from_bytes(&actual[..length]).unwrap();
        assert_eq!(updated.amount_of_patches, 2);

        flash.write(0x11000, &settings_block).unwrap();
        let mut other = patch.clone();
        other.name = "different".into();
        let other_json = serde_json::to_vec(&other).unwrap();
        assert!(embassy_futures::block_on(insert(&mut flash, partition, 1, &other_json)).is_err());
        embassy_futures::block_on(insert(&mut flash, partition, 1, &json)).unwrap();
        flash.read(0x11000, &mut readback).unwrap();
        let length = soundbank::block_value(&readback, SOUNDBANK_SETTINGS_KEY, &mut actual)
            .unwrap()
            .unwrap();
        let updated: SoundBank = postcard::from_bytes(&actual[..length]).unwrap();
        assert_eq!(updated.amount_of_patches, 2);
    }

    #[test]
    fn validation_rejects_missing_waveforms_and_samples() {
        let patch = Patch::from_postcard(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp"
        ))
        .unwrap();
        let settings = SoundBank {
            version: 1,
            name: "test".into(),
            amount_of_patches: 1,
            amount_of_waveforms: 0,
            amount_of_samples: 0,
            amound_of_sampler_patches: 0,
            waveform_counts: [0; 5],
            sample_counts: [0; 2],
        };
        assert!(validate_patch(&patch, &settings, &Inventory::new()).is_err());
    }

    #[test]
    fn sample_upload_validates_real_sample_length_and_loop_bounds() {
        let mut patch: Patch = serde_json::from_slice(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/src/zz_sampler_piano_c4.json"
        ))
        .unwrap();
        let mut inventory = Inventory::new();
        inventory.samples[12] = Some(20_000);
        let settings = SoundBank {
            version: 1,
            name: "test".into(),
            amount_of_patches: 1,
            amount_of_waveforms: 0,
            amount_of_samples: 13,
            amound_of_sampler_patches: 0,
            waveform_counts: [0; 5],
            sample_counts: [13, 0],
        };
        assert!(validate_patch(&patch, &settings, &inventory).is_ok());
        let SoundSource::Samples(ref mut config) = patch.source else {
            panic!("expected sample patch");
        };
        config.one_shot = false;
        config.loop_start = 100;
        config.loop_end = 10_000;
        assert!(validate_patch(&patch, &settings, &inventory).is_ok());
        let SoundSource::Samples(ref mut config) = patch.source else {
            panic!("expected sample patch");
        };
        config.loop_end = 10_001;
        assert!(validate_patch(&patch, &settings, &inventory).is_err());
        inventory.samples[12] = Some(19_999);
        assert!(validate_patch(&patch, &settings, &inventory).is_err());
    }
}
