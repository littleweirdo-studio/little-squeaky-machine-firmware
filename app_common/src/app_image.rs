pub fn supported_header(words: &[u32; 6]) -> bool {
    let first = words[0].to_le_bytes();
    first[0] == 0xe9
        && (1..=16).contains(&first[1])
        && words[3] as u16 == 9
        && words[5].to_le_bytes()[3] == 1
}

pub fn compatible_header(header: &[u8]) -> bool {
    header.len() >= 96 && supported_header(&read_words(header))
}

fn read_words<const N: usize>(bytes: &[u8]) -> [u32; N] {
    core::array::from_fn(|index| {
        let offset = index * 4;
        u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_hashed_esp32s3_image_header() {
        let mut header = [0; 6];
        header[0] = 0x0000_02e9;
        header[3] = 9;
        header[5] = 0x0100_0000;
        assert!(supported_header(&header));
        header[3] = 0;
        assert!(!supported_header(&header));
        header[3] = 9;
        header[5] = 0;
        assert!(!supported_header(&header));
        header[5] = 0x0100_0000;
        header[0] = 0xffff_ffff;
        assert!(!supported_header(&header));
    }

    #[test]
    fn checks_compatible_header_without_requiring_a_project_name() {
        let mut header = [0; 96];
        header[0] = 0xe9;
        header[1] = 1;
        header[12] = 9;
        header[23] = 1;
        header[28..32].copy_from_slice(&56u32.to_le_bytes());
        header[32..36].copy_from_slice(&0xabcd_5432u32.to_le_bytes());
        header[80..88].copy_from_slice(b"lsm_app_");

        assert!(compatible_header(&header));
        assert!(!compatible_header(&header[..95]));
        header[80] = b'x';
        assert!(compatible_header(&header));
        header[12] = 0;
        assert!(!compatible_header(&header));
    }
}
