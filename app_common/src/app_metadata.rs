//! Launcher metadata stored immediately after the ESP application descriptor.

pub const IMAGE_OFFSET: u32 = 24 + 8 + 256;
pub const BYTE_LEN: usize = 48;
pub const NAME_LEN: usize = 40;
const MAGIC: [u8; 4] = *b"LSMA";
const VERSION: u8 = 1;

/// An icon identifier stored in an app image.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, num_enum::TryFromPrimitive)]
pub enum Icon {
    MusicBox = 1,
    Microphone,
    Wifi,
    Cat,
    Dog,
    Penguin,
    Rocket,
    Default,
}

#[cfg(feature = "launcher-icons")]
impl little_weirdo_gui::menu::MenuIcon for Icon {
    fn draw<D>(
        &self,
        target: &mut D,
        position: embedded_graphics::prelude::Point,
    ) -> Result<(), D::Error>
    where
        D: embedded_graphics::prelude::DrawTarget<
            Color = embedded_graphics::pixelcolor::BinaryColor,
        >,
    {
        use embedded_graphics::{image::Image, pixelcolor::BinaryColor, Drawable};
        use embedded_icon::{
            mdi::size24px::{Cat, Dog, MicrophoneVariant, MusicBoxMultiple, Penguin, Rocket, WifiSync, HelpBox},
            NewIcon,
        };

        match self {
            Self::MusicBox => {
                Image::new(&MusicBoxMultiple::new(BinaryColor::Off), position).draw(target)
            }
            Self::Microphone => {
                Image::new(&MicrophoneVariant::new(BinaryColor::Off), position).draw(target)
            }
            Self::Wifi => Image::new(&WifiSync::new(BinaryColor::Off), position).draw(target),
            Self::Cat => Image::new(&Cat::new(BinaryColor::Off), position).draw(target),
            Self::Dog => Image::new(&Dog::new(BinaryColor::Off), position).draw(target),
            Self::Penguin => Image::new(&Penguin::new(BinaryColor::Off), position).draw(target),
            Self::Rocket => Image::new(&Rocket::new(BinaryColor::Off), position).draw(target),
            Self::Default => Image::new(&HelpBox::new(BinaryColor::Off), position).draw(target),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppMetadata {
    bytes: [u8; BYTE_LEN],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataError {
    UnsupportedVersion,
    InvalidIcon,
    InvalidName,
    InvalidFormat,
}

impl AppMetadata {
    /// Creates metadata for an app. Names must contain 1 to 40 printable ASCII bytes.
    ///
    /// # Panics
    /// Panics if the name is empty, too long, or contains non-printable ASCII.
    pub const fn new(name: &str, icon: Icon) -> Self {
        let name = name.as_bytes();
        assert!(!name.is_empty() && name.len() <= NAME_LEN);
        let mut bytes = [0; BYTE_LEN];
        bytes[0] = MAGIC[0];
        bytes[1] = MAGIC[1];
        bytes[2] = MAGIC[2];
        bytes[3] = MAGIC[3];
        bytes[4] = VERSION;
        bytes[5] = icon as u8;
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
        if Icon::try_from(bytes[5]).is_err() {
            return Err(MetadataError::InvalidIcon);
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

    pub fn icon(&self) -> Icon {
        Icon::try_from(self.bytes[5]).expect("validated app icon")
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
    fn metadata_round_trips() {
        let metadata = AppMetadata::new("A NAME LONGER THAN THE MENU", Icon::Cat);
        let parsed = AppMetadata::parse(metadata.to_bytes()).unwrap().unwrap();
        assert_eq!(parsed.name(), "A NAME LONGER THAN THE MENU");
        assert_eq!(parsed.icon(), Icon::Cat);
    }

    #[test]
    fn known_icons_keep_their_image_identifiers() {
        for (byte, icon) in [
            (1, Icon::MusicBox),
            (2, Icon::Microphone),
            (3, Icon::Wifi),
            (4, Icon::Cat),
            (5, Icon::Dog),
            (6, Icon::Penguin),
            (7, Icon::Rocket),
        ] {
            let metadata = AppMetadata::new("TEST", icon);
            assert_eq!(metadata.to_bytes()[5], byte);
            let mut image = AppMetadata::new("TEST", Icon::Cat).to_bytes();
            image[5] = byte;
            assert_eq!(AppMetadata::parse(image).unwrap().unwrap().icon(), icon);
        }
    }

    #[cfg(feature = "launcher-icons")]
    #[test]
    fn icons_draw_the_existing_launcher_images() {
        use embedded_graphics::{
            image::Image, mock_display::MockDisplay, pixelcolor::BinaryColor, prelude::Point,
            Drawable,
        };
        use embedded_icon::{
            mdi::size24px::{Cat, Dog, MicrophoneVariant, MusicBoxMultiple, Penguin, Rocket, Wifi},
            NewIcon,
        };
        use little_weirdo_gui::menu::MenuIcon;

        macro_rules! assert_image {
            ($icon:expr, $image:ty) => {{
                let mut actual = MockDisplay::new();
                let mut expected = MockDisplay::new();
                $icon.draw(&mut actual, Point::zero()).unwrap();
                Image::new(&<$image>::new(BinaryColor::Off), Point::zero())
                    .draw(&mut expected)
                    .unwrap();
                assert_eq!(actual, expected);
            }};
        }

        assert_image!(Icon::MusicBox, MusicBoxMultiple);
        assert_image!(Icon::Microphone, MicrophoneVariant);
        assert_image!(Icon::Wifi, Wifi);
        assert_image!(Icon::Cat, Cat);
        assert_image!(Icon::Dog, Dog);
        assert_image!(Icon::Penguin, Penguin);
        assert_image!(Icon::Rocket, Rocket);
    }

    #[test]
    fn supports_maximum_length_name() {
        let name = "1234567890123456789012345678901234567890";
        assert_eq!(
            AppMetadata::parse(AppMetadata::new(name, Icon::Cat).to_bytes())
                .unwrap()
                .unwrap()
                .name(),
            name
        );
    }

    #[test]
    fn distinguishes_absent_and_malformed_metadata() {
        assert_eq!(AppMetadata::parse([0xff; BYTE_LEN]), Ok(None));
        let mut bytes = AppMetadata::new("TEST", Icon::Cat).to_bytes();
        bytes[4] = 2;
        assert_eq!(
            AppMetadata::parse(bytes),
            Err(MetadataError::UnsupportedVersion)
        );
        bytes[4] = VERSION;
        bytes[5] = 255;
        assert_eq!(AppMetadata::parse(bytes), Err(MetadataError::InvalidIcon));
        bytes[5] = 0;
        assert_eq!(AppMetadata::parse(bytes), Err(MetadataError::InvalidIcon));
        bytes[5] = 4;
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
