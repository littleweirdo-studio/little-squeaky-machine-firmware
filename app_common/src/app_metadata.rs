//! Launcher metadata stored immediately after the ESP application descriptor.

pub const IMAGE_OFFSET: u32 = 24 + 8 + 256;
pub const BYTE_LEN: usize = 48;
pub const NAME_LEN: usize = 40;
const MAGIC: [u8; 4] = *b"LSMA";
const VERSION: u8 = 1;

pub mod icon {
    pub const MUSIC_BOX: u8 = 1;
    pub const MICROPHONE: u8 = 2;
    pub const WIFI: u8 = 3;
    pub const CAT: u8 = 4;
    pub const DOG: u8 = 5;
    pub const PENGUIN: u8 = 6;
    pub const ROCKET: u8 = 7;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppMetadata {
    bytes: [u8; BYTE_LEN],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataError {
    UnsupportedVersion,
    InvalidName,
    InvalidFormat,
}

impl AppMetadata {
    /// Creates metadata for an app. Names must contain 1 to 40 printable ASCII bytes.
    ///
    /// # Panics
    /// Panics if the name is empty, too long, or contains non-printable ASCII.
    pub const fn new(name: &str, icon: u8) -> Self {
        let name = name.as_bytes();
        assert!(!name.is_empty() && name.len() <= NAME_LEN);
        let mut bytes = [0; BYTE_LEN];
        bytes[0] = MAGIC[0];
        bytes[1] = MAGIC[1];
        bytes[2] = MAGIC[2];
        bytes[3] = MAGIC[3];
        bytes[4] = VERSION;
        bytes[5] = icon;
        bytes[6] = name.len() as u8;
        let mut index = 0;
        while index < name.len() {
            assert!(name[index] >= b' ' && name[index] <= b'~');
            bytes[8 + index] = name[index];
            index += 1;
        }
        Self { bytes }
    }

    pub const fn to_bytes(self) -> [u8; BYTE_LEN] {
        self.bytes
    }

    /// Parses metadata, returning `None` when the marker is absent.
    ///
    /// # Errors
    /// Returns an error for an unsupported version or invalid metadata.
    pub fn parse(bytes: [u8; BYTE_LEN]) -> Result<Option<Self>, MetadataError> {
        if bytes[..4] != MAGIC {
            return Ok(None);
        }
        if bytes[4] != VERSION {
            return Err(MetadataError::UnsupportedVersion);
        }
        let len = usize::from(bytes[6]);
        if len == 0
            || len > NAME_LEN
            || !bytes[8..8 + len]
                .iter()
                .all(|byte| (b' '..=b'~').contains(byte))
        {
            return Err(MetadataError::InvalidName);
        }
        if bytes[7] != 0 || bytes[8 + len..].iter().any(|&byte| byte != 0) {
            return Err(MetadataError::InvalidFormat);
        }
        Ok(Some(Self { bytes }))
    }

    pub fn name(&self) -> &str {
        // Parsed or constructed names contain only printable ASCII.
        core::str::from_utf8(&self.bytes[8..8 + usize::from(self.bytes[6])])
            .expect("validated app name")
    }

    pub const fn icon(&self) -> u8 {
        self.bytes[5]
    }
}

/// Adds launcher metadata to an ESP app image.
#[macro_export]
macro_rules! app_metadata {
    ($name:expr, $icon:expr) => {
        #[used]
        #[unsafe(link_section = ".flash.appdesc.lsm")]
        static APP_LAUNCHER_METADATA: [u8; $crate::app_metadata::BYTE_LEN] =
            $crate::app_metadata::AppMetadata::new($name, $icon).to_bytes();
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_round_trips_and_retains_unknown_icons() {
        let metadata = AppMetadata::new("A NAME LONGER THAN THE MENU", 250);
        let parsed = AppMetadata::parse(metadata.to_bytes()).unwrap().unwrap();
        assert_eq!(parsed.name(), "A NAME LONGER THAN THE MENU");
        assert_eq!(parsed.icon(), 250);
    }

    #[test]
    fn supports_maximum_length_name() {
        let name = "1234567890123456789012345678901234567890";
        assert_eq!(
            AppMetadata::parse(AppMetadata::new(name, 0).to_bytes())
                .unwrap()
                .unwrap()
                .name(),
            name
        );
    }

    #[test]
    fn distinguishes_absent_and_malformed_metadata() {
        assert_eq!(AppMetadata::parse([0xff; BYTE_LEN]), Ok(None));
        let mut bytes = AppMetadata::new("TEST", icon::CAT).to_bytes();
        bytes[4] = 2;
        assert_eq!(
            AppMetadata::parse(bytes),
            Err(MetadataError::UnsupportedVersion)
        );
        bytes[4] = VERSION;
        bytes[8] = 0xff;
        assert_eq!(AppMetadata::parse(bytes), Err(MetadataError::InvalidName));
        bytes[8] = b'T';
        bytes[7] = 1;
        assert_eq!(AppMetadata::parse(bytes), Err(MetadataError::InvalidFormat));
        bytes[7] = 0;
        bytes[6] = 41;
        assert_eq!(AppMetadata::parse(bytes), Err(MetadataError::InvalidName));
        bytes[6] = 0;
        assert_eq!(AppMetadata::parse(bytes), Err(MetadataError::InvalidName));
    }
}
