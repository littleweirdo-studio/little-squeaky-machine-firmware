#[cfg(target_os = "none")]
use embassy_net::tcp::TcpSocket;
use esp_bootloader_esp_idf::partitions::{
    AppPartitionSubType, PartitionEntry, PartitionTable, PartitionType,
};
#[cfg(target_os = "none")]
use esp_bootloader_esp_idf::partitions::{
    FlashStorage, PARTITION_TABLE_MAX_LEN, read_partition_table,
};

const SECTOR: usize = 4096;

fn subtype(slot: u8) -> Option<AppPartitionSubType> {
    match slot {
        1 => Some(AppPartitionSubType::Ota0),
        2 => Some(AppPartitionSubType::Ota1),
        3 => Some(AppPartitionSubType::Ota2),
        4 => Some(AppPartitionSubType::Ota3),
        5 => Some(AppPartitionSubType::Ota4),
        6 => Some(AppPartitionSubType::Ota5),
        _ => None,
    }
}

fn overlaps(a: PartitionEntry, b: PartitionEntry) -> bool {
    let a_start = u64::from(a.offset());
    let b_start = u64::from(b.offset());
    a_start < b_start + u64::from(b.len()) && b_start < a_start + u64::from(a.len())
}

fn authorized_target(
    table: &PartitionTable<'_>,
    running: PartitionEntry,
    slot: u8,
) -> Result<PartitionEntry, &'static str> {
    let kind = subtype(slot).ok_or("invalid slot")?;
    let target = table
        .find_partition(PartitionType::App(kind))
        .map_err(|_| "partition table error")?
        .ok_or("slot does not exist")?;
    if overlaps(target, running) {
        return Err("cannot overwrite the running app");
    }
    if target.len() != 1024 * 1024 || target.offset() % SECTOR as u32 != 0 || target.is_read_only()
    {
        return Err("invalid or read-only slot");
    }
    let mut found = false;
    for entry in table.iter() {
        if entry.offset() == target.offset()
            && entry.partition_type() == target.partition_type()
            && !found
        {
            found = true;
        } else if overlaps(target, entry) {
            return Err("overlapping partitions");
        }
    }
    Ok(target)
}

#[cfg(target_os = "none")]
fn target(flash: &mut FlashStorage<'_>, slot: u8) -> Result<PartitionEntry, &'static str> {
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let table = read_partition_table(flash, &mut buffer).map_err(|_| "partition table error")?;
    let running = table
        .booted_partition()
        .map_err(|_| "cannot identify running app")?
        .ok_or("cannot identify running app")?;
    authorized_target(&table, running, slot)
}

#[cfg(target_os = "none")]
pub(crate) async fn read_body(
    socket: &mut TcpSocket<'_>,
    buffered: &[u8],
    buffered_pos: &mut usize,
    destination: &mut [u8],
) -> Result<(), &'static str> {
    let mut filled = 0;
    let available = (buffered.len() - *buffered_pos).min(destination.len());
    destination[..available].copy_from_slice(&buffered[*buffered_pos..*buffered_pos + available]);
    *buffered_pos += available;
    filled += available;
    while filled < destination.len() {
        let n = socket
            .read(&mut destination[filled..])
            .await
            .map_err(|_| "upload connection failed")?;
        if n == 0 {
            return Err("upload was interrupted");
        }
        filled += n;
    }
    Ok(())
}

#[cfg(target_os = "none")]
pub async fn receive(
    socket: &mut TcpSocket<'_>,
    flash: &mut FlashStorage<'_>,
    slot: u8,
    length: usize,
    buffered: &[u8],
) -> Result<(), &'static str> {
    if buffered.len() > length {
        return Err("unexpected upload data");
    }
    let partition = target(flash, slot)?;
    if length > partition.len() as usize {
        return Err("image exceeds slot");
    }
    let mut first = [0xffu8; SECTOR];
    let mut block = [0xffu8; SECTOR];
    let first_len = length.min(SECTOR);
    let mut buffered_pos = 0;
    read_body(socket, buffered, &mut buffered_pos, &mut first[..first_len]).await?;
    let require_marker = slot != 1;
    if !crate::image::compatible_header(&first[..first_len], require_marker) {
        return Err("incompatible image");
    }
    {
        let mut region = partition.as_auto_flash_region(flash);
        region
            .erase(0, SECTOR as u32)
            .map_err(|_| "flash erase failed")?;
        let mut offset = first_len;
        while offset < length {
            let count = (length - offset).min(SECTOR);
            block.fill(0xff);
            read_body(socket, buffered, &mut buffered_pos, &mut block[..count]).await?;
            region
                .erase(offset as u32, (offset + SECTOR) as u32)
                .map_err(|_| "flash erase failed")?;
            region
                .write(offset as u32, &block[..count.next_multiple_of(16)])
                .map_err(|_| "flash write failed")?;
            offset += count;
        }
        region
            .write(0, &first[..first_len.next_multiple_of(16)])
            .map_err(|_| "flash write failed")?;
    }
    let validation = {
        let mut region = partition.as_auto_flash_region(flash);
        crate::image::validate(length, require_marker, |offset, bytes| {
            region
                .read(offset as u32, bytes)
                .map_err(|_| "flash read failed")
        })
    }
    .and_then(|()| {
        partition
            .sha256(flash)
            .map(|_| ())
            .map_err(|_| "image hash failed")
    });
    if let Err(error) = validation {
        if let Err(erase_error) = partition
            .as_auto_flash_region(flash)
            .erase(0, SECTOR as u32)
        {
            esp_println::println!("failed to invalidate rejected image: {erase_error:?}");
            return Err("image rejected; could not invalidate slot");
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(all(test, not(target_os = "none")))]
mod tests {
    use super::*;
    use esp_bootloader_esp_idf::partitions::{
        FlashStorage, PARTITION_TABLE_MAX_LEN, read_partition_table,
    };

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
    fn rejects_running_and_overlapping_slots_but_allows_other_app_slots() {
        let mut flash = FlashStorage::new();
        let mut bytes = [0xff; PARTITION_TABLE_MAX_LEN];
        write_entry(&mut bytes, 0, 0, 0, 0x20000, 0x80000);
        for index in 0..6 {
            write_entry(
                &mut bytes,
                index + 1,
                0,
                0x10 + index as u8,
                0xa0000 + index as u32 * 0x100000,
                0x100000,
            );
        }
        flash.write(0x8000, &bytes).unwrap();
        let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        let running = table
            .find_partition(PartitionType::App(AppPartitionSubType::Ota2))
            .unwrap()
            .unwrap();
        for slot in 1..=6 {
            let result = authorized_target(&table, running, slot).map(|p| p.offset());
            if slot == 3 {
                assert_eq!(result, Err("cannot overwrite the running app"));
            } else {
                assert_eq!(result, Ok(0xa0000 + (slot as u32 - 1) * 0x100000));
            }
        }
        assert!(authorized_target(&table, running, 7).is_err());

        write_entry(&mut bytes, 7, 1, 0x82, 0x5a0000, 0x1000);
        flash.write(0x8000, &bytes).unwrap();
        let table = read_partition_table(&mut flash, &mut buffer).unwrap();
        assert_eq!(
            authorized_target(&table, running, 6).map(|p| p.offset()),
            Err("overlapping partitions")
        );
    }
}
