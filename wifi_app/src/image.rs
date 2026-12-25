pub fn compatible_header(header: &[u8], require_marker: bool) -> bool {
    header.len() >= 96
        && header[0] == 0xe9
        && (1..=16).contains(&header[1])
        && u16::from_le_bytes([header[12], header[13]]) == 9
        && header[23] == 1
        && (!require_marker
            || (u32::from_le_bytes([header[28], header[29], header[30], header[31]]) >= 56
                && header[32..36] == 0xabcd_5432u32.to_le_bytes()
                && &header[80..88] == b"lsm_app_"))
}

pub fn validate(
    length: usize,
    require_marker: bool,
    mut read: impl FnMut(usize, &mut [u8]) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if length < 96 {
        return Err("invalid image size");
    }
    let mut header = [0u8; 96];
    read(0, &mut header)?;
    if !compatible_header(&header, require_marker) {
        return Err("incompatible image");
    }
    let mut offset = 24usize;
    let mut checksum = 0xefu8;
    let mut data = [0u8; 256];
    for _ in 0..header[1] {
        if offset
            .checked_add(8)
            .filter(|end| *end <= length - 32)
            .is_none()
        {
            return Err("invalid segment header");
        }
        let mut segment = [0u8; 8];
        read(offset, &mut segment)?;
        let size = u32::from_le_bytes([segment[4], segment[5], segment[6], segment[7]]) as usize;
        offset += 8;
        let end = offset
            .checked_add(size)
            .filter(|end| *end <= length - 32)
            .ok_or("invalid segment size")?;
        if size % 4 != 0 {
            return Err("invalid segment alignment");
        }
        while offset < end {
            let count = (end - offset).min(data.len());
            read(offset, &mut data[..count])?;
            for byte in &data[..count] {
                checksum ^= byte;
            }
            offset += count;
        }
    }
    let checksum_end = offset.checked_add(16).ok_or("invalid image size")? & !15;
    if checksum_end.checked_add(32) != Some(length) {
        return Err("invalid image length");
    }
    let mut stored = [0u8; 1];
    read(checksum_end - 1, &mut stored)?;
    if stored[0] != checksum {
        return Err("image checksum failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> [u8; 144] {
        let mut image = [0; 144];
        image[0] = 0xe9;
        image[1] = 1;
        image[12] = 9;
        image[23] = 1;
        image[28..32].copy_from_slice(&64u32.to_le_bytes());
        image[32..36].copy_from_slice(&0xabcd_5432u32.to_le_bytes());
        image[80..88].copy_from_slice(b"lsm_app_");
        image[111] = 0xfc;
        image
    }

    fn check(image: &[u8]) -> Result<(), &'static str> {
        validate(image.len(), true, |offset, output| {
            let input = image
                .get(offset..offset + output.len())
                .ok_or("read out of bounds")?;
            output.copy_from_slice(input);
            Ok(())
        })
    }

    #[test]
    fn accepts_complete_compatible_image() {
        assert_eq!(check(&image()), Ok(()));
    }

    #[test]
    fn synth_slot_accepts_the_existing_synth_descriptor() {
        let mut data = image();
        data[80..88].copy_from_slice(b"little_s");
        data[111] = 0xef ^ data[32..96].iter().fold(0, |sum, byte| sum ^ byte);
        assert!(check(&data).is_err());
        assert_eq!(
            validate(data.len(), false, |offset, output| {
                output.copy_from_slice(&data[offset..offset + output.len()]);
                Ok(())
            }),
            Ok(())
        );
    }

    #[test]
    fn rejects_truncated_incompatible_or_corrupt_images() {
        let original = image();
        assert!(check(&original[..110]).is_err());
        let mut invalid = original;
        invalid[12] = 0;
        assert!(check(&invalid).is_err());
        invalid = original;
        invalid[80] = b'x';
        assert!(check(&invalid).is_err());
        invalid = original;
        invalid[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(check(&invalid).is_err());
        invalid = original;
        invalid[50] ^= 1;
        assert_eq!(check(&invalid), Err("image checksum failed"));
        invalid = original;
        invalid[111] ^= 1;
        assert_eq!(check(&invalid), Err("image checksum failed"));
    }
}
