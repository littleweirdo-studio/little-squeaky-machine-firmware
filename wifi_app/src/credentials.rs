use crc::{CRC_32_ISO_HDLC, Crc};
use esp_bootloader_esp_idf::partitions::{
    FlashStorage, PARTITION_TABLE_MAX_LEN, PartitionEntry, PartitionTable, read_partition_table,
};

const SECTOR: u32 = 4096;
const RECORD_LEN: usize = 112;
const CRC: Crc<u32> = Crc::<u32>::new(&CRC_32_ISO_HDLC);

#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    ssid: [u8; 32],
    ssid_len: usize,
    password: [u8; 64],
    password_len: usize,
}

impl Credentials {
    pub fn new(ssid: &[u8], password: &[u8]) -> Result<Self, &'static str> {
        let valid_password = match password.len() {
            8..=63 => password.iter().all(|b| (0x20..=0x7e).contains(b)),
            64 => password.iter().all(u8::is_ascii_hexdigit),
            _ => false,
        };
        if ssid.is_empty() || ssid.len() > 32 || ssid.contains(&0) || !valid_password {
            return Err("unsupported WPS credentials");
        }
        let mut result = Self {
            ssid: [0; 32],
            ssid_len: ssid.len(),
            password: [0; 64],
            password_len: password.len(),
        };
        result.ssid[..ssid.len()].copy_from_slice(ssid);
        result.password[..password.len()].copy_from_slice(password);
        Ok(result)
    }

    pub fn ssid(&self) -> &[u8] {
        &self.ssid[..self.ssid_len]
    }

    pub fn password(&self) -> &[u8] {
        &self.password[..self.password_len]
    }
}

#[derive(Default)]
pub struct WpsConnection {
    completed: bool,
    wpa2_compatible: Option<bool>,
}

impl WpsConnection {
    pub fn completed(&mut self) {
        self.completed = true;
    }

    pub fn connected(&mut self, wpa2_compatible: bool) {
        self.wpa2_compatible = Some(wpa2_compatible);
    }

    pub fn disconnected(&mut self) {
        self.wpa2_compatible = None;
    }

    pub fn security(&self, connected: bool) -> Option<bool> {
        if self.completed && connected {
            self.wpa2_compatible
        } else {
            None
        }
    }
}

fn partition(table: &PartitionTable<'_>) -> Result<PartitionEntry, &'static str> {
    let mut found = None;
    for entry in table.iter() {
        let label = entry.label();
        let len = label
            .iter()
            .position(|b| *b == 0 || *b == 0xff)
            .unwrap_or(label.len());
        if &label[..len] == b"wifi_config" {
            if found.is_some()
                || entry.raw_type() != 1
                || entry.raw_subtype() != 0x06
                || entry.offset() != 0x12000
                || entry.len() != 2 * SECTOR
                || entry.is_read_only()
            {
                return Err("invalid Wi-Fi configuration partition");
            }
            found = Some(entry);
        }
    }
    let target = found.ok_or("Wi-Fi configuration partition missing")?;
    let mut skipped_target = false;
    for entry in table.iter() {
        let start = u64::from(entry.offset());
        let end = start + u64::from(entry.len());
        if !skipped_target && entry.label() == target.label() && entry.offset() == target.offset() {
            skipped_target = true;
        } else if start < u64::from(target.offset() + target.len())
            && end > u64::from(target.offset())
        {
            return Err("Wi-Fi configuration partition overlaps");
        }
    }
    Ok(target)
}

fn locate(flash: &mut FlashStorage<'_>) -> Result<PartitionEntry, &'static str> {
    let mut buffer = [0; PARTITION_TABLE_MAX_LEN];
    let table = read_partition_table(flash, &mut buffer).map_err(|_| "partition table error")?;
    partition(&table)
}

fn encode(credentials: &Credentials, generation: u32) -> [u8; RECORD_LEN] {
    let mut record = [0xff; RECORD_LEN];
    record[..4].copy_from_slice(b"LSMW");
    record[4] = 1;
    record[5] = credentials.ssid_len as u8;
    record[6] = credentials.password_len as u8;
    record[7] = 0;
    record[8..12].copy_from_slice(&generation.to_le_bytes());
    record[12..44].copy_from_slice(&credentials.ssid);
    record[44..108].copy_from_slice(&credentials.password);
    let checksum = CRC.checksum(&record[..108]);
    record[108..].copy_from_slice(&checksum.to_le_bytes());
    record
}

fn decode(record: &[u8; RECORD_LEN]) -> Option<(u32, Credentials)> {
    if &record[..4] != b"LSMW" || record[4] != 1 || record[7] != 0 {
        return None;
    }
    let checksum = u32::from_le_bytes(record[108..112].try_into().ok()?);
    if CRC.checksum(&record[..108]) != checksum {
        return None;
    }
    let ssid_len = usize::from(record[5]);
    let password_len = usize::from(record[6]);
    let ssid = record[12..44].get(..ssid_len)?;
    let password = record[44..108].get(..password_len)?;
    let credentials = Credentials::new(ssid, password).ok()?;
    let generation = u32::from_le_bytes(record[8..12].try_into().ok()?);
    Some((generation, credentials))
}

fn records(
    flash: &mut FlashStorage<'_>,
    partition: PartitionEntry,
) -> Result<([[u8; RECORD_LEN]; 2], bool), &'static str> {
    let mut raw = [[0; RECORD_LEN]; 2];
    let mut region = partition.as_auto_flash_region(flash);
    for (index, record) in raw.iter_mut().enumerate() {
        region
            .read(index as u32 * SECTOR, record)
            .map_err(|_| "Wi-Fi credentials read failed")?;
    }
    let corrupt = raw
        .iter()
        .any(|r| r.iter().any(|b| *b != 0xff) && decode(r).is_none());
    Ok((raw, corrupt))
}

fn latest(raw: &[[u8; RECORD_LEN]; 2]) -> Option<(usize, u32, Credentials)> {
    let a = decode(&raw[0]).map(|(generation, credentials)| (0, generation, credentials));
    let b = decode(&raw[1]).map(|(generation, credentials)| (1, generation, credentials));
    match (a, b) {
        (Some(a), Some(b)) if (b.1.wrapping_sub(a.1) as i32) > 0 => Some(b),
        (Some(a), _) => Some(a),
        (None, b) => b,
    }
}

pub fn load(flash: &mut FlashStorage<'_>) -> Result<(Option<Credentials>, bool), &'static str> {
    let partition = locate(flash)?;
    let (raw, corrupt) = records(flash, partition)?;
    Ok((latest(&raw).map(|(_, _, credentials)| credentials), corrupt))
}

pub fn save(flash: &mut FlashStorage<'_>, credentials: &Credentials) -> Result<(), &'static str> {
    let partition = locate(flash)?;
    let (raw, _) = records(flash, partition)?;
    let (index, generation) = match latest(&raw) {
        Some((index, generation, _)) => (1 - index, generation.wrapping_add(1)),
        None => (0, 0),
    };
    let encoded = encode(credentials, generation);
    let mut region = partition.as_auto_flash_region(flash);
    let offset = index as u32 * SECTOR;
    region
        .erase(offset, offset + SECTOR)
        .map_err(|_| "Wi-Fi credentials erase failed")?;
    region
        .write(offset, &encoded)
        .map_err(|_| "Wi-Fi credentials write failed")?;
    let mut verify = [0; RECORD_LEN];
    region
        .read(offset, &mut verify)
        .map_err(|_| "Wi-Fi credentials read failed")?;
    if verify != encoded {
        return Err("Wi-Fi credentials verification failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wps_success_and_connection_can_arrive_in_either_order() {
        let mut connection = WpsConnection::default();
        connection.connected(true);
        assert_eq!(connection.security(true), None);
        connection.completed();
        assert_eq!(connection.security(true), Some(true));

        let mut connection = WpsConnection::default();
        connection.completed();
        assert_eq!(connection.security(false), None);
        connection.connected(true);
        assert_eq!(connection.security(true), Some(true));
    }

    #[test]
    fn wps_disconnect_invalidates_previous_association() {
        let mut connection = WpsConnection::default();
        connection.connected(false);
        connection.disconnected();
        connection.completed();
        assert_eq!(connection.security(false), None);
        assert_eq!(connection.security(true), None);
        connection.connected(false);
        assert_eq!(connection.security(true), Some(false));
    }

    #[test]
    fn rejects_invalid_credentials() {
        assert!(Credentials::new(b"", b"12345678").is_err());
        assert!(Credentials::new(b"network", b"short").is_err());
        assert!(Credentials::new(b"network", &[b'z'; 64]).is_err());
        assert!(Credentials::new(&[1; 32], &[b'a'; 64]).is_ok());
    }

    #[test]
    fn ignores_interrupted_new_record_and_handles_counter_wrap() {
        let old = Credentials::new(b"old", b"password").unwrap();
        let new = Credentials::new(b"new", b"password2").unwrap();
        let a = encode(&old, u32::MAX);
        let mut b = encode(&new, 0);
        assert_eq!(latest(&[a, b]).map(|(index, _, _)| index), Some(1));
        b[50] ^= 1;
        let selected = latest(&[a, b]).unwrap();
        assert_eq!(selected.0, 0);
        assert!(selected.2 == old);
    }

    #[test]
    fn saves_alternating_records_and_recovers_from_corruption() {
        let mut flash = FlashStorage::new();
        let mut table = [0xff; PARTITION_TABLE_MAX_LEN];
        table[..32].fill(0);
        table[..2].copy_from_slice(&0x50aau16.to_le_bytes());
        table[2] = 1;
        table[3] = 6;
        table[4..8].copy_from_slice(&0x12000u32.to_le_bytes());
        table[8..12].copy_from_slice(&0x2000u32.to_le_bytes());
        table[12..23].copy_from_slice(b"wifi_config");
        flash.write(0x8000, &table).unwrap();
        flash.erase(0x12000, 0x14000).unwrap();
        assert!(matches!(load(&mut flash), Ok((None, false))));

        let old = Credentials::new(b"first", b"password").unwrap();
        let new = Credentials::new(b"second", b"password2").unwrap();
        save(&mut flash, &old).unwrap();
        save(&mut flash, &new).unwrap();
        assert!(load(&mut flash).unwrap().0 == Some(new));

        flash.write(0x13000, b"X").unwrap();
        let (loaded, corrupt) = load(&mut flash).unwrap();
        assert!(corrupt);
        assert!(loaded == Some(old));

        table.copy_within(..32, 32);
        table[44..60].fill(0);
        table[44..49].copy_from_slice(b"other");
        flash.write(0x8000, &table).unwrap();
        assert_eq!(
            load(&mut flash).err(),
            Some("Wi-Fi configuration partition overlaps")
        );
    }
}
