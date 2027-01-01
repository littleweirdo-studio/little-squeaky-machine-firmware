use app_common::app_metadata::{self, AppMetadata, MetadataError};
use esp_bootloader_esp_idf::{
    ota_updater::OtaUpdater,
    partitions::{AppPartitionSubType, Error, FlashStorage, PARTITION_TABLE_MAX_LEN},
};

#[derive(Debug, PartialEq, Eq)]
pub enum ImageMetadata {
    Missing,
    Valid(AppMetadata),
    Invalid(MetadataError),
}

pub fn image_metadata(
    flash: &mut FlashStorage<'_>,
    subtype: AppPartitionSubType,
) -> Result<ImageMetadata, Error> {
    use esp_bootloader_esp_idf::partitions::{PartitionType, read_partition_table};
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let table = read_partition_table(flash, &mut buffer)?;
    let partition =
        table
            .find_partition(PartitionType::App(subtype))?
            .ok_or(Error::InvalidPartition {
                expected_size: 0,
                expected_type: PartitionType::App(subtype),
            })?;
    let metadata_end = app_metadata::IMAGE_OFFSET + app_metadata::BYTE_LEN as u32;
    if partition.len() < metadata_end {
        return Ok(ImageMetadata::Missing);
    }
    let mut header = [0u32; 9];
    read_words(flash, partition.offset(), &mut header)?;
    if header[7] < 256 + app_metadata::BYTE_LEN as u32 || header[8] != 0xabcd_5432 {
        return Ok(ImageMetadata::Missing);
    }
    let offset = partition
        .offset()
        .checked_add(app_metadata::IMAGE_OFFSET)
        .ok_or(Error::StorageError)?;
    let mut words = [0u32; app_metadata::BYTE_LEN / 4];
    read_words(flash, offset, &mut words)?;
    let mut bytes = [0; app_metadata::BYTE_LEN];
    for (chunk, word) in bytes.chunks_exact_mut(4).zip(words) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    Ok(match AppMetadata::parse(bytes) {
        Ok(Some(metadata)) => ImageMetadata::Valid(metadata),
        Ok(None) => ImageMetadata::Missing,
        Err(error) => ImageMetadata::Invalid(error),
    })
}

pub fn image_available(
    flash: &mut FlashStorage<'_>,
    subtype: AppPartitionSubType,
) -> Result<bool, Error> {
    use esp_bootloader_esp_idf::partitions::{PartitionType, read_partition_table};
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let table = read_partition_table(flash, &mut buffer)?;
    let partition =
        table
            .find_partition(PartitionType::App(subtype))?
            .ok_or(Error::InvalidPartition {
                expected_size: 0,
                expected_type: PartitionType::App(subtype),
            })?;
    let mut header = [0u32; 6];
    read_words(flash, partition.offset(), &mut header)?;
    if !app_common::app_image::supported_header(&header) {
        return Ok(false);
    }
    match partition.sha256(flash) {
        Ok(_) => Ok(true),
        Err(Error::InvalidImage) => Ok(false),
        Err(error) => Err(error),
    }
}

fn read_words<const N: usize>(
    flash: &mut FlashStorage<'_>,
    offset: u32,
    words: &mut [u32; N],
) -> Result<(), Error> {
    #[cfg(target_os = "none")]
    flash.read(offset, words).map_err(|_| Error::StorageError)?;
    #[cfg(not(target_os = "none"))]
    {
        for (index, word) in words.iter_mut().enumerate() {
            let mut bytes = [0u8; 4];
            flash.read(offset + index as u32 * 4, &mut bytes)?;
            *word = u32::from_le_bytes(bytes);
        }
    }
    Ok(())
}

pub fn select_app(flash: &mut FlashStorage<'_>, subtype: AppPartitionSubType) -> Result<(), Error> {
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let mut updater = OtaUpdater::new(flash, &mut buffer)?;
    let mut ota = updater.ota_data()?;
    // Version 0.7.0 calculates sequence zero for the last OTA slot from factory.
    // Selecting ota_0 first avoids that bug for any number of slots.
    if subtype != AppPartitionSubType::Ota0
        && ota.current_app_partition()? == AppPartitionSubType::Factory
    {
        ota.set_current_app_partition(AppPartitionSubType::Ota0)?;
    }
    if let Err(error) = ota.set_current_app_partition(subtype) {
        ota.set_current_app_partition(AppPartitionSubType::Factory)?;
        return Err(error);
    }
    if ota.current_app_partition()? != subtype {
        return Err(Error::InvalidState);
    }
    Ok(())
}

#[cfg(all(test, not(target_os = "none")))]
mod tests {
    use super::*;
    use app_common::boot_selection::select_launcher;
    static FLASH_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn partition_layout_is_aligned_nonoverlapping_and_fits_flash() {
        let mut ranges = std::vec::Vec::new();
        let mut app_subtypes = std::vec::Vec::new();
        for line in include_str!("../partitions.csv").lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let fields: std::vec::Vec<_> = line.split(',').map(str::trim).collect();
            let start = u32::from_str_radix(fields[3].trim_start_matches("0x"), 16).unwrap();
            let size = fields[4];
            let (number, multiplier) = if let Some(number) = size.strip_suffix('M') {
                (number, 1024 * 1024)
            } else if let Some(number) = size.strip_suffix('K') {
                (number, 1024)
            } else {
                panic!("unexpected partition size: {size}");
            };
            let end = start + number.parse::<u32>().unwrap() * multiplier;
            assert!(end <= 16 * 1024 * 1024);
            if fields[1] == "app" {
                assert_eq!(start % 0x10000, 0);
                if fields[2].starts_with("ota_") {
                    assert_eq!(end - start, 1024 * 1024);
                }
                app_subtypes.push(fields[2]);
            }
            ranges.push((start, end));
        }
        ranges.sort_unstable();
        assert!(ranges.windows(2).all(|pair| pair[0].1 <= pair[1].0));
        assert_eq!(
            app_subtypes,
            [
                "factory", "ota_0", "ota_1", "ota_2", "ota_3", "ota_4", "ota_5"
            ]
        );
    }

    fn write_entry(table: &mut [u8], index: usize, kind: u8, subtype: u8, offset: u32, size: u32) {
        let entry = &mut table[index * 32..][..32];
        entry.fill(0);
        entry[..2].copy_from_slice(&0x50aau16.to_le_bytes());
        entry[2] = kind;
        entry[3] = subtype;
        entry[4..8].copy_from_slice(&offset.to_le_bytes());
        entry[8..12].copy_from_slice(&size.to_le_bytes());
    }

    #[test]
    fn reads_metadata_only_after_a_complete_app_descriptor() {
        let _guard = FLASH_LOCK.lock().unwrap();
        let mut flash = FlashStorage::new();
        let mut table = [0xff; PARTITION_TABLE_MAX_LEN];
        write_entry(&mut table, 0, 0, 0x10, 0x30000, 0x10000);
        flash.write(0x8000, &table).unwrap();
        let mut image = [0u8; app_metadata::IMAGE_OFFSET as usize + app_metadata::BYTE_LEN];
        image[28..32].copy_from_slice(&(304u32).to_le_bytes());
        image[32..36].copy_from_slice(&0xabcd_5432u32.to_le_bytes());
        image[288..]
            .copy_from_slice(&AppMetadata::new("MY APP", app_metadata::Icon::Dog).to_bytes());
        flash.write(0x30000, &image).unwrap();
        assert_eq!(
            image_metadata(&mut flash, AppPartitionSubType::Ota0),
            Ok(ImageMetadata::Valid(AppMetadata::new(
                "MY APP",
                app_metadata::Icon::Dog
            )))
        );
        image[28..32].copy_from_slice(&256u32.to_le_bytes());
        flash.write(0x30000, &image).unwrap();
        assert_eq!(
            image_metadata(&mut flash, AppPartitionSubType::Ota0),
            Ok(ImageMetadata::Missing)
        );
        image[28..32].copy_from_slice(&304u32.to_le_bytes());
        image[288 + 4] = 2;
        flash.write(0x30000, &image).unwrap();
        assert_eq!(
            image_metadata(&mut flash, AppPartitionSubType::Ota0),
            Ok(ImageMetadata::Invalid(MetadataError::UnsupportedVersion))
        );
        image[288 + 4] = 1;
        image[288 + 5] = 255;
        flash.write(0x30000, &image).unwrap();
        assert_eq!(
            image_metadata(&mut flash, AppPartitionSubType::Ota0),
            Ok(ImageMetadata::Invalid(MetadataError::InvalidIcon))
        );
    }

    #[test]
    fn all_six_slots_can_be_selected_from_factory_and_return_to_launcher() {
        let _guard = FLASH_LOCK.lock().unwrap();
        let slots = [
            AppPartitionSubType::Ota0,
            AppPartitionSubType::Ota1,
            AppPartitionSubType::Ota2,
            AppPartitionSubType::Ota3,
            AppPartitionSubType::Ota4,
            AppPartitionSubType::Ota5,
        ];
        let mut flash = FlashStorage::new();
        let mut table = [0xff; PARTITION_TABLE_MAX_LEN];
        write_entry(&mut table, 0, 1, 0, 0x9000, 0x2000);
        write_entry(&mut table, 1, 0, 0, 0x20000, 0x10000);
        for index in 0..6 {
            write_entry(
                &mut table,
                index + 2,
                0,
                0x10 + index as u8,
                0x30000,
                0x10000,
            );
        }
        flash.write(0x8000, &table).unwrap();
        flash.erase(0x30000, 0x40000).unwrap();
        assert_eq!(
            image_available(&mut flash, AppPartitionSubType::Ota0),
            Ok(false)
        );
        let mut image = [0u8; 80];
        image[0] = 0xe9;
        image[1] = 1;
        image[12] = 9;
        image[23] = 1;
        image[24..28].copy_from_slice(&0x3fc8_0000u32.to_le_bytes());
        image[28..32].copy_from_slice(&4u32.to_le_bytes());
        image[32..36].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
        image[47] = 0xab;
        image[48..].copy_from_slice(&[
            0x15, 0xd0, 0x11, 0x51, 0xf0, 0x16, 0x7d, 0x6a, 0xec, 0x7d, 0x18, 0x09, 0xa4, 0x3d,
            0xa1, 0x18, 0x8f, 0x9b, 0xd2, 0x40, 0x29, 0x0a, 0xc9, 0xfd, 0x0a, 0xce, 0xec, 0x31,
            0x66, 0x14, 0x59, 0x5d,
        ]);
        flash.write(0x30000, &image).unwrap();
        for &slot in &slots {
            assert_eq!(image_available(&mut flash, slot), Ok(true));
        }
        image[32] ^= 1;
        flash.write(0x30000, &image).unwrap();
        for &slot in &slots {
            assert_eq!(image_available(&mut flash, slot), Ok(false));
        }
        let mut compatible_image = [0u8; 144];
        compatible_image[0] = 0xe9;
        compatible_image[1] = 1;
        compatible_image[12] = 9;
        compatible_image[23] = 1;
        compatible_image[24..28].copy_from_slice(&0x3fc8_0000u32.to_le_bytes());
        compatible_image[28..32].copy_from_slice(&64u32.to_le_bytes());
        compatible_image[32..36].copy_from_slice(&0xabcd_5432u32.to_le_bytes());
        compatible_image[80..88].copy_from_slice(b"lsm_app_");
        compatible_image[111] = 0xfc;
        compatible_image[112..].copy_from_slice(&[
            0x36, 0xbc, 0x14, 0x6d, 0x42, 0x00, 0x8d, 0x27, 0x96, 0xc8, 0xd0, 0xa2, 0x4c, 0x16,
            0xf7, 0xaf, 0x64, 0xd0, 0xb5, 0x31, 0xb5, 0x27, 0x8d, 0x1d, 0xf0, 0xa3, 0xa5, 0x99,
            0x44, 0xbc, 0x1a, 0x7d,
        ]);
        flash.write(0x30000, &compatible_image).unwrap();
        for &slot in &slots[1..] {
            assert_eq!(image_available(&mut flash, slot), Ok(true));
        }
        for slot in slots {
            flash.erase(0x9000, 0xb000).unwrap();
            select_app(&mut flash, slot).unwrap();
            let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
            assert_eq!(
                OtaUpdater::new(&mut flash, &mut buffer)
                    .unwrap()
                    .selected_partition(),
                Ok(slot)
            );
            select_launcher(&mut flash).unwrap();
            assert_eq!(
                OtaUpdater::new(&mut flash, &mut buffer)
                    .unwrap()
                    .selected_partition(),
                Ok(AppPartitionSubType::Factory)
            );
            select_app(&mut flash, slot).unwrap();
            select_launcher(&mut flash).unwrap();
            assert_eq!(
                OtaUpdater::new(&mut flash, &mut buffer)
                    .unwrap()
                    .selected_partition(),
                Ok(AppPartitionSubType::Factory)
            );
        }
        for from in slots {
            for to in slots {
                select_launcher(&mut flash).unwrap();
                select_app(&mut flash, from).unwrap();
                select_app(&mut flash, to).unwrap();
                let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
                assert_eq!(
                    OtaUpdater::new(&mut flash, &mut buffer)
                        .unwrap()
                        .selected_partition(),
                    Ok(to),
                    "switching from {from:?} to {to:?}"
                );
            }
        }
        flash.erase(0x8000, 0x9000).unwrap();
        assert!(select_app(&mut flash, AppPartitionSubType::Ota0).is_err());
        assert!(select_launcher(&mut flash).is_err());
    }
}
