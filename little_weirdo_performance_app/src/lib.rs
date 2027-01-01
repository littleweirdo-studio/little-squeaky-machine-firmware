#![cfg_attr(not(test), no_std)]
#![cfg(test)]

extern crate alloc;

mod display_text;
mod return_button;
mod soundbank_flash;

#[cfg(test)]
mod return_tests {
    use super::{return_button::ReturnButton, soundbank_flash::SoundbankFlash};
    use embedded_storage::{ReadStorage, Storage};
    use esp_bootloader_esp_idf::partitions::{Error, FlashStorage};
    use little_weirdo_filesystem::{WeirdoFileSystem, memory_storage::MemoryStorage};

    #[test]
    fn return_requires_release_debounce_and_a_new_press() {
        let mut button = ReturnButton::new();
        assert!(!button.update(true, 0));
        assert!(!button.update(true, 20_000));
        assert!(!button.update(false, 21_000));
        assert!(!button.update(true, 22_000));
        assert!(!button.update(false, 24_000));
        assert!(!button.update(true, 25_000));
        assert!(!button.update(true, 29_999));
        assert!(button.update(true, 30_000));
        assert!(!button.update(true, 40_000));
        assert!(!button.update(false, 41_000));
        assert!(!button.update(true, 42_000));
        assert!(button.update(true, 47_000));
    }

    #[test]
    fn soundbank_reads_unaligned_and_cross_chunk_data_without_writing() {
        let data: std::vec::Vec<u8> = (0..=255).cycle().take(5000).collect();
        let mut source = WeirdoFileSystem::new(MemoryStorage::new(32768), 0, 32768).unwrap();
        source.format().unwrap();
        source.write_key_value(42, &data).unwrap();
        let mut flash = FlashStorage::new();
        flash.write(0x10000, source.storage.dump()).unwrap();
        let mut storage = SoundbankFlash {
            flash,
            capacity: 4 * 65536,
        };
        let mut output = [0; 301];
        storage.read(0x10001, &mut output).unwrap();
        assert_eq!(&output, &source.storage.dump()[1..302]);
        assert_eq!(storage.write(0x10000, b"change"), Err(Error::NotSupported));
        assert_eq!(storage.read(u32::MAX, &mut output), Err(Error::OutOfBounds));
        let mut filesystem = WeirdoFileSystem::new(storage, 0x10000, 32768).unwrap();
        let mut restored = std::vec![0; data.len()];
        assert_eq!(
            filesystem.read_key_value(42, &mut restored).unwrap(),
            data.len() as u32
        );
        assert_eq!(restored, data);
    }
}
