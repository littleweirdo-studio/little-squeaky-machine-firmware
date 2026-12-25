use crc::{CRC_32_ISO_HDLC, Crc};
use esp_bootloader_esp_idf::partitions::{
    FlashStorage, PARTITION_TABLE_MAX_LEN, PartitionEntry, PartitionTable, read_partition_table,
};

#[cfg(target_os = "none")]
use embassy_net::tcp::TcpSocket;

pub const SIZE: u32 = 0x0080_0000;
const OFFSET: u32 = 0x006a_0000;
const SECTOR: usize = 4096;
const CRC: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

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

fn write_sector(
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
}
