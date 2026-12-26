use crc::{CRC_32_ISO_HDLC, Crc};
use esp_bootloader_esp_idf::partitions::{
    FlashStorage, PARTITION_TABLE_MAX_LEN, PartitionEntry, PartitionTable, read_partition_table,
};

#[cfg(target_os = "none")]
use embassy_net::tcp::TcpSocket;

pub const SIZE: u32 = 0x0080_0000;
const OFFSET: u32 = 0x006a_0000;
pub(crate) const SECTOR: usize = 4096;
const CRC: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);
pub(crate) const BLOCK: usize = 2048;
pub(crate) const HEADER: usize = 15;
pub const WAVEFORM_BYTES: usize = 1200;

pub(crate) fn block_value(
    block: &[u8],
    key: u32,
    output: &mut [u8],
) -> Result<Option<usize>, &'static str> {
    if block.len() != BLOCK || block[0] != b'O' {
        return Err("invalid soundbank block");
    }
    let stored_key = u32::from_le_bytes([block[1], block[2], block[3], block[4]]);
    if stored_key != key {
        return Ok(None);
    }
    let length = usize::from(u16::from_le_bytes([block[5], block[6]]));
    let next = u32::from_le_bytes([block[7], block[8], block[9], block[10]]);
    let total = u32::from_le_bytes([block[11], block[12], block[13], block[14]]);
    if length == 0
        || length > BLOCK - HEADER
        || length > output.len()
        || total != length as u32
        || next != 0xffff
    {
        return Err("invalid soundbank entry");
    }
    output[..length].copy_from_slice(&block[HEADER..HEADER + length]);
    Ok(Some(length))
}

pub fn patch_json(bytes: &[u8]) -> Result<alloc::string::String, &'static str> {
    let patch = little_weirdo::synth::patch::Patch::from_postcard(bytes)
        .map_err(|_| "invalid patch data")?;
    serde_json::to_string(&patch).map_err(|_| "patch JSON serialization failed")
}

#[derive(Debug, PartialEq, Eq)]
enum ContentsBlock {
    End,
    Skip,
    Record(usize),
}

fn contents_block(block: &[u8]) -> Result<ContentsBlock, &'static str> {
    if block.len() != BLOCK {
        return Err("invalid soundbank block");
    }
    match block[0] {
        b'E' => return Ok(ContentsBlock::End),
        b'O' => {}
        _ => return Err("invalid soundbank block status"),
    }
    let key = u32::from_le_bytes([block[1], block[2], block[3], block[4]]);
    let length = usize::from(u16::from_le_bytes([block[5], block[6]]));
    if length > BLOCK - HEADER {
        return Err("invalid soundbank block length");
    }
    let base = key % 1000;
    if key < 200 {
        let next = u32::from_le_bytes([block[7], block[8], block[9], block[10]]);
        let total = u32::from_le_bytes([block[11], block[12], block[13], block[14]]);
        if length == 0 || length > 512 || total != length as u32 || next != 0xffff {
            return Err("invalid patch block");
        }
        let payload = &block[HEADER..HEADER + length];
        let mut name_length = 0usize;
        for (index, &byte) in payload.iter().take(5).enumerate() {
            let part = usize::from(byte & 0x7f)
                .checked_mul(1usize << (index * 7))
                .ok_or("invalid patch name")?;
            name_length = name_length.checked_add(part).ok_or("invalid patch name")?;
            if byte & 0x80 == 0 {
                let end = (index + 1)
                    .checked_add(name_length)
                    .filter(|&end| end <= length)
                    .ok_or("invalid patch name")?;
                return Ok(ContentsBlock::Record(HEADER + end));
            }
        }
        Err("invalid patch name")
    } else if base == 998 || base == 999 {
        Ok(ContentsBlock::Record(HEADER + length))
    } else if key < 900 {
        Ok(ContentsBlock::Record(HEADER))
    } else {
        Ok(ContentsBlock::Skip)
    }
}

fn contents_chunk_prefix(length: usize) -> [u8; 7] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let chunk_length = length + 2;
    [
        HEX[(chunk_length >> 8) & 0xf],
        HEX[(chunk_length >> 4) & 0xf],
        HEX[chunk_length & 0xf],
        b'\r',
        b'\n',
        length as u8,
        (length >> 8) as u8,
    ]
}

fn partition(table: &PartitionTable<'_>, writable: bool) -> Result<PartitionEntry, &'static str> {
    let mut found = None;
    for entry in table.iter() {
        let label = entry.label();
        let len = label
            .iter()
            .position(|b| *b == 0 || *b == 0xff)
            .unwrap_or(label.len());
        if &label[..len] == b"soundbank" {
            if found.is_some()
                || entry.raw_type() != 1
                || entry.raw_subtype() != 6
                || entry.offset() != OFFSET
                || entry.len() != SIZE
                || (writable && entry.is_read_only())
            {
                return Err("invalid or read-only soundbank partition");
            }
            found = Some(entry);
        }
    }
    let target = found.ok_or("soundbank partition missing")?;
    let mut skipped_target = false;
    for entry in table.iter() {
        let start = u64::from(entry.offset());
        let end = start + u64::from(entry.len());
        if !skipped_target && entry.label() == target.label() && entry.offset() == target.offset() {
            skipped_target = true;
        } else if start < u64::from(OFFSET) + u64::from(SIZE) && end > u64::from(OFFSET) {
            return Err("soundbank partition overlaps");
        }
    }
    Ok(target)
}

#[cfg(target_os = "none")]
pub fn target(
    flash: &mut FlashStorage<'_>,
    writable: bool,
) -> Result<PartitionEntry, &'static str> {
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let table = read_partition_table(flash, &mut buffer).map_err(|_| "partition table error")?;
    let target = partition(&table, writable)?;
    if u64::from(target.offset()) + u64::from(target.len()) > flash.capacity() as u64 {
        return Err("soundbank exceeds flash capacity");
    }
    Ok(target)
}

pub(crate) fn write_sector(
    flash: &mut FlashStorage<'_>,
    partition: PartitionEntry,
    offset: u32,
    block: &mut [u8; SECTOR],
) -> Result<(), &'static str> {
    let checksum = CRC.checksum(block);
    let mut region = partition.as_auto_flash_region(flash);
    region
        .erase(offset, offset + SECTOR as u32)
        .map_err(|_| "soundbank erase failed; restore the soundbank")?;
    region
        .write(offset, block)
        .map_err(|_| "soundbank write failed; restore the soundbank")?;
    region
        .read(offset, block)
        .map_err(|_| "soundbank verification read failed; restore the soundbank")?;
    if CRC.checksum(block) != checksum {
        return Err("soundbank verification failed; restore the soundbank");
    }
    Ok(())
}

#[cfg(target_os = "none")]
pub async fn receive(
    socket: &mut TcpSocket<'_>,
    flash: &mut FlashStorage<'_>,
    buffered: &[u8],
) -> Result<(), &'static str> {
    let partition = target(flash, true)?;
    let mut block = [0u8; SECTOR];
    let mut buffered_pos = 0;
    for offset in (0..SIZE).step_by(SECTOR) {
        crate::upload::read_body(socket, buffered, &mut buffered_pos, &mut block)
            .await
            .map_err(|_| "soundbank upload interrupted; restore the soundbank")?;
        write_sector(flash, partition, offset, &mut block)?;
    }
    Ok(())
}

#[cfg(target_os = "none")]
pub async fn send(
    socket: &mut TcpSocket<'_>,
    flash: &mut FlashStorage<'_>,
    partition: PartitionEntry,
) -> Result<(), &'static str> {
    let mut block = [0u8; SECTOR];
    let mut region = partition.as_auto_flash_region(flash);
    for offset in (0..SIZE).step_by(SECTOR) {
        region
            .read(offset, &mut block)
            .map_err(|_| "soundbank read failed")?;
        crate::write_all(socket, &block)
            .await
            .map_err(|_| "soundbank download connection failed")?;
    }
    socket
        .flush()
        .await
        .map_err(|_| "soundbank download connection failed")
}

#[cfg(target_os = "none")]
pub async fn read_value(
    flash: &mut FlashStorage<'_>,
    partition: PartitionEntry,
    key: u32,
    output: &mut [u8],
) -> Result<usize, &'static str> {
    let mut buffer = [0u8; SECTOR];
    let mut region = partition.as_auto_flash_region(flash);
    for offset in (0..SIZE).step_by(SECTOR) {
        region
            .read(offset, &mut buffer)
            .map_err(|_| "soundbank read failed")?;
        for block in buffer.chunks_exact(BLOCK) {
            if block[0] == b'E' {
                return Err("soundbank entry not found");
            }
            if let Some(length) = block_value(block, key, output)? {
                return Ok(length);
            }
        }
        embassy_futures::yield_now().await;
    }
    Err("soundbank entry not found")
}

#[cfg(target_os = "none")]
pub async fn send_contents(
    socket: &mut TcpSocket<'_>,
    flash: &mut FlashStorage<'_>,
    partition: PartitionEntry,
) -> Result<(), &'static str> {
    let mut buffer = [0u8; SECTOR];
    let mut region = partition.as_auto_flash_region(flash);
    for offset in (0..SIZE).step_by(SECTOR) {
        region
            .read(offset, &mut buffer)
            .map_err(|_| "soundbank read failed")?;
        for block in buffer.chunks_exact(BLOCK) {
            match contents_block(block)? {
                ContentsBlock::End => {
                    crate::write_all(socket, b"2\r\n\0\0\r\n0\r\n\r\n")
                        .await
                        .map_err(|_| "soundbank contents connection failed")?;
                    return socket
                        .flush()
                        .await
                        .map_err(|_| "soundbank contents connection failed");
                }
                ContentsBlock::Skip => {}
                ContentsBlock::Record(length) => {
                    crate::write_all(socket, &contents_chunk_prefix(length))
                        .await
                        .map_err(|_| "soundbank contents connection failed")?;
                    crate::write_all(socket, &block[..length])
                        .await
                        .map_err(|_| "soundbank contents connection failed")?;
                    crate::write_all(socket, b"\r\n")
                        .await
                        .map_err(|_| "soundbank contents connection failed")?;
                }
            }
        }
        embassy_futures::yield_now().await;
    }
    crate::write_all(socket, b"2\r\n\0\0\r\n0\r\n\r\n")
        .await
        .map_err(|_| "soundbank contents connection failed")?;
    socket
        .flush()
        .await
        .map_err(|_| "soundbank contents connection failed")
}

#[cfg(all(test, not(target_os = "none")))]
mod tests {
    use super::*;

    fn write_entry(
        table: &mut [u8],
        index: usize,
        label: &[u8],
        kind: u8,
        subtype: u8,
        offset: u32,
        size: u32,
    ) {
        let entry = &mut table[index * 32..][..32];
        entry.fill(0);
        entry[..2].copy_from_slice(&0x50aau16.to_le_bytes());
        entry[2] = kind;
        entry[3] = subtype;
        entry[4..8].copy_from_slice(&offset.to_le_bytes());
        entry[8..12].copy_from_slice(&size.to_le_bytes());
        entry[12..12 + label.len()].copy_from_slice(label);
    }

    #[test]
    fn soundbank_partition_rejects_wrong_layout_overlap_and_read_only_writes() {
        let mut flash = FlashStorage::new();
        let mut bytes = [0xff; PARTITION_TABLE_MAX_LEN];
        write_entry(&mut bytes, 0, b"soundbank", 1, 6, OFFSET, SIZE);
        flash.write(0x8000, &bytes).unwrap();
        let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        assert_eq!(partition(&table, true).map(|p| p.offset()), Ok(OFFSET));

        bytes[28] = 2;
        flash.write(0x8000, &bytes).unwrap();
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        assert!(partition(&table, true).is_err());
        assert!(partition(&table, false).is_ok());

        bytes[28] = 0;
        write_entry(&mut bytes, 1, b"other", 0, 0x10, OFFSET - 4096, 8192);
        flash.write(0x8000, &bytes).unwrap();
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        assert!(partition(&table, false).is_err());

        bytes[32..64].fill(0xff);
        bytes[4..8].copy_from_slice(&(OFFSET + 4096).to_le_bytes());
        flash.write(0x8000, &bytes).unwrap();
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        assert!(partition(&table, true).is_err());
    }

    #[test]
    fn writing_a_sector_round_trips_and_rejects_out_of_bounds() {
        let mut flash = FlashStorage::new();
        let mut bytes = [0xff; PARTITION_TABLE_MAX_LEN];
        write_entry(&mut bytes, 0, b"test", 1, 6, 0x10000, 4096);
        flash.write(0x8000, &bytes).unwrap();
        let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        let target = table.iter().next().unwrap();
        let mut block = [0x5a; SECTOR];
        write_sector(&mut flash, target, 0, &mut block).unwrap();
        let mut readback = [0; SECTOR];
        target
            .as_auto_flash_region(&mut flash)
            .read(0, &mut readback)
            .unwrap();
        assert_eq!(readback, [0x5a; SECTOR]);
        block.fill(0xa5);
        write_sector(&mut flash, target, 0, &mut block).unwrap();
        assert_eq!(block, [0xa5; SECTOR]);
        assert!(write_sector(&mut flash, target, 4096, &mut block).is_err());
    }

    #[test]
    fn contents_records_include_names_and_only_headers_for_audio() {
        let mut block = [0; BLOCK];
        block[0] = b'O';
        block[5..7].copy_from_slice(&100u16.to_le_bytes());
        block[7..11].copy_from_slice(&0xffffu32.to_le_bytes());
        block[11..15].copy_from_slice(&100u32.to_le_bytes());
        block[15] = 4;
        block[16..20].copy_from_slice(b"name");
        for (key, expected) in [(0u32, 20), (1999, 115), (998, 115), (700, 15), (200, 15)] {
            block[1..5].copy_from_slice(&key.to_le_bytes());
            assert_eq!(contents_block(&block), Ok(ContentsBlock::Record(expected)));
        }
        block[1..5].copy_from_slice(&1700u32.to_le_bytes());
        assert_eq!(contents_block(&block), Ok(ContentsBlock::Skip));
        block[5..7].copy_from_slice(&2048u16.to_le_bytes());
        assert!(contents_block(&block).is_err());
        block[0] = b'E';
        assert_eq!(contents_block(&block), Ok(ContentsBlock::End));
    }

    #[test]
    fn contents_chunk_prefix_frames_small_and_maximum_records() {
        assert_eq!(contents_chunk_prefix(15), *b"011\r\n\x0f\0");
        assert_eq!(contents_chunk_prefix(2048), *b"802\r\n\0\x08");
    }

    #[test]
    fn individual_value_requires_complete_single_block() {
        let mut block = [0u8; BLOCK];
        block[0] = b'O';
        block[1..5].copy_from_slice(&200u32.to_le_bytes());
        block[5..7].copy_from_slice(&3u16.to_le_bytes());
        block[7..11].copy_from_slice(&0xffffu32.to_le_bytes());
        block[11..15].copy_from_slice(&3u32.to_le_bytes());
        block[15..18].copy_from_slice(b"abc");
        let mut output = [0; 3];
        assert_eq!(block_value(&block, 201, &mut output), Ok(None));
        assert_eq!(block_value(&block, 200, &mut output), Ok(Some(3)));
        assert_eq!(&output, b"abc");
        block[7..11].copy_from_slice(&1200u32.to_le_bytes());
        assert!(block_value(&block, 200, &mut output).is_err());
        block[7..11].copy_from_slice(&0xffffu32.to_le_bytes());
        block[11..15].copy_from_slice(&4u32.to_le_bytes());
        assert!(block_value(&block, 200, &mut output).is_err());
        assert!(block_value(&block, 200, &mut output[..2]).is_err());
    }

    #[test]
    fn patch_download_is_json_that_round_trips_real_patches() {
        for bytes in [
            &include_bytes!("../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp")[..],
            &include_bytes!(
                "../../soundbank/data/squeaky_weirdo/patches/bank0/zz_sf_zz_z127_gunshot.lwp"
            )[..],
        ] {
            let json = patch_json(bytes).unwrap();
            let decoded: little_weirdo::synth::patch::Patch = serde_json::from_str(&json).unwrap();
            let mut original = [0u8; 512];
            let mut round_trip = [0u8; 512];
            let patch = little_weirdo::synth::patch::Patch::from_postcard(bytes).unwrap();
            assert_eq!(
                postcard::to_slice(&patch, &mut original).unwrap(),
                postcard::to_slice(&decoded, &mut round_trip).unwrap()
            );
        }
        let mut saved = little_weirdo::synth::patch::Patch::from_postcard(include_bytes!(
            "../../soundbank/data/squeaky_weirdo/patches/bank0/basic_test.lwp"
        ))
        .unwrap();
        saved.waveform_banks.voices[0] = 4;
        saved.noise_gate.synth_enabled = true;
        let mut buffer = [0u8; 512];
        let bytes = postcard::to_slice(&saved, &mut buffer).unwrap();
        let json = patch_json(bytes).unwrap();
        let decoded: little_weirdo::synth::patch::Patch = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.waveform_banks, saved.waveform_banks);
        assert_eq!(decoded.noise_gate, saved.noise_gate);
        assert!(patch_json(b"invalid").is_err());
    }
}
