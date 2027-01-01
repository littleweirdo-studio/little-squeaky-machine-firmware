use embedded_storage::{ReadStorage, Storage};
use esp_bootloader_esp_idf::partitions::{Error, FlashStorage};

pub struct SoundbankFlash<'d> {
    pub flash: FlashStorage<'d>,
    pub capacity: usize,
}

impl ReadStorage for SoundbankFlash<'_> {
    type Error = Error;

    fn read(&mut self, mut offset: u32, mut bytes: &mut [u8]) -> Result<(), Error> {
        let end = (offset as usize)
            .checked_add(bytes.len())
            .ok_or(Error::OutOfBounds)?;
        if end > self.capacity() {
            return Err(Error::OutOfBounds);
        }
        let mut words = [0u32; 64];
        while !bytes.is_empty() {
            let prefix = (offset % 4) as usize;
            let count = bytes.len().min(words.len() * 4 - prefix);
            let word_count = (prefix + count).div_ceil(4);
            read_words(
                &mut self.flash,
                offset - prefix as u32,
                &mut words[..word_count],
            )?;
            for (index, output) in bytes[..count].iter_mut().enumerate() {
                let position = prefix + index;
                *output = words[position / 4].to_le_bytes()[position % 4];
            }
            offset += count as u32;
            bytes = &mut bytes[count..];
        }
        Ok(())
    }

    fn capacity(&self) -> usize {
        self.capacity
    }
}

impl Storage for SoundbankFlash<'_> {
    fn write(&mut self, _offset: u32, _bytes: &[u8]) -> Result<(), Error> {
        Err(Error::NotSupported)
    }
}

fn read_words(flash: &mut FlashStorage<'_>, offset: u32, words: &mut [u32]) -> Result<(), Error> {
    #[cfg(target_os = "none")]
    flash.read(offset, words).map_err(|_| Error::StorageError)?;
    #[cfg(not(target_os = "none"))]
    for (index, word) in words.iter_mut().enumerate() {
        let mut bytes = [0u8; 4];
        flash.read(offset + index as u32 * 4, &mut bytes)?;
        *word = u32::from_le_bytes(bytes);
    }
    Ok(())
}
