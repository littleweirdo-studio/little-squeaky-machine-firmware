pub fn supported_header(words: &[u32; 6]) -> bool {
    let first = words[0].to_le_bytes();
    first[0] == 0xe9
        && (1..=16).contains(&first[1])
        && words[3] as u16 == 9
        && words[5].to_le_bytes()[3] == 1
}

pub fn has_launcher_contract(words: &[u32; 16]) -> bool {
    words[1] >= 56
        && words[2] == 0xabcd_5432
        && words[14] == u32::from_le_bytes(*b"lsm_")
        && words[15] == u32::from_le_bytes(*b"app_")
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
}
