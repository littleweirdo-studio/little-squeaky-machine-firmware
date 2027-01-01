use alloc::{format, string::String};
use app_common::app_metadata::{AppMetadata, icon};
use embedded_graphics::{
    Drawable,
    image::Image,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point},
};
use embedded_icon::{
    NewIcon,
    mdi::size24px::{Application, Cat, Dog, MicrophoneVariant, MusicBoxMultiple, Penguin, Wifi},
};
use little_weirdo_gui::{
    DrawItem, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable,
    menu::{Menu, MenuIcon},
};

pub const APP_COUNT: usize = 6;

#[derive(Clone, Copy)]
enum AppIcon {
    Generic,
    Synth,
    Example,
    Wifi,
    App4,
    App5,
    App6,
}

impl MenuIcon for AppIcon {
    fn draw<D>(&self, target: &mut D, position: Point) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        match self {
            Self::Generic => Image::new(&Application::new(BinaryColor::Off), position).draw(target),
            Self::Synth => {
                Image::new(&MusicBoxMultiple::new(BinaryColor::Off), position).draw(target)
            }
            Self::Example => {
                Image::new(&MicrophoneVariant::new(BinaryColor::Off), position).draw(target)
            }
            Self::Wifi => Image::new(&Wifi::new(BinaryColor::Off), position).draw(target),
            Self::App4 => Image::new(&Cat::new(BinaryColor::Off), position).draw(target),
            Self::App5 => Image::new(&Dog::new(BinaryColor::Off), position).draw(target),
            Self::App6 => Image::new(&Penguin::new(BinaryColor::Off), position).draw(target),
        }
    }
}

pub struct LauncherMenu {
    menu: Menu<AppIcon>,
    selected: usize,
    available: [bool; APP_COUNT],
}

impl LauncherMenu {
    pub fn new(available: [bool; APP_COUNT], metadata: [Option<AppMetadata>; APP_COUNT]) -> Self {
        let mut menu = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
        for (index, (is_available, metadata)) in available.into_iter().zip(metadata).enumerate() {
            let fallback = format!("APP {}", index + 1);
            let name = metadata
                .as_ref()
                .map_or(fallback.as_str(), AppMetadata::name);
            let icon = match metadata.map(|metadata| metadata.icon()) {
                Some(icon::MUSIC_BOX) => AppIcon::Synth,
                Some(icon::MICROPHONE) => AppIcon::Example,
                Some(icon::WIFI) => AppIcon::Wifi,
                Some(icon::CAT) => AppIcon::App4,
                Some(icon::DOG) => AppIcon::App5,
                Some(icon::PENGUIN) => AppIcon::App6,
                _ => AppIcon::Generic,
            };
            let title = display_title(name, is_available);
            menu.add(
                title,
                icon,
                NO_MENU_EVENT.clone(),
                NO_ACTIVITY_EVENT.clone(),
            );
        }
        let mut launcher = Self {
            menu,
            selected: 0,
            available,
        };
        if !available[0] && available.iter().any(|&item| item) {
            launcher.scroll(false);
        }
        launcher
    }

    pub fn scroll(&mut self, clockwise: bool) {
        if !self.available.iter().any(|&item| item) {
            return;
        }
        loop {
            if clockwise {
                self.menu.prev();
                self.selected = if self.selected == 0 {
                    APP_COUNT - 1
                } else {
                    self.selected - 1
                };
            } else {
                self.menu.next();
                self.selected = (self.selected + 1) % APP_COUNT;
            }
            if self.available[self.selected] {
                break;
            }
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        self.menu.draw(target)
    }
}

fn display_title(name: &str, available: bool) -> String {
    let max = if available { 15 } else { 9 };
    let mut title: String = name.chars().take(max).collect();
    if !available {
        title.push_str(" (N/A)");
    }
    title
}

#[cfg(test)]
mod tests {
    use super::*;
    use little_weirdo_gui::MAPPING_SIGNAL;

    #[test]
    fn scrolling_skips_unavailable_slots_and_tracks_the_highlight() {
        let mut menu = LauncherMenu::new([true; APP_COUNT], [None; APP_COUNT]);
        for (clockwise, expected) in [
            (true, 5),
            (true, 4),
            (true, 3),
            (true, 2),
            (true, 1),
            (true, 0),
            (false, 1),
            (false, 2),
            (false, 3),
            (false, 4),
            (false, 5),
            (false, 0),
        ] {
            menu.scroll(clockwise);
            assert_eq!(menu.selected(), expected);
            while MAPPING_SIGNAL.try_receive().is_ok() {}
            menu.menu.select();
            assert!(MAPPING_SIGNAL.try_receive().is_ok());
            assert_eq!(MAPPING_SIGNAL.try_receive().unwrap().id as usize, expected);
        }
        let mut menu =
            LauncherMenu::new([false, true, false, false, true, false], [None; APP_COUNT]);
        assert_eq!(menu.selected(), 1);
        for (clockwise, expected) in [(false, 4), (false, 1), (true, 4), (true, 1)] {
            menu.scroll(clockwise);
            assert_eq!(menu.selected(), expected);
            while MAPPING_SIGNAL.try_receive().is_ok() {}
            menu.menu.select();
            assert!(MAPPING_SIGNAL.try_receive().is_ok());
            assert_eq!(MAPPING_SIGNAL.try_receive().unwrap().id as usize, expected);
        }
    }

    #[test]
    fn keeps_selection_stable_with_one_or_no_available_apps() {
        for (availability, selected) in [
            ([false, false, false, true, false, false], 3),
            ([false; APP_COUNT], 0),
        ] {
            let mut menu = LauncherMenu::new(availability, [None; APP_COUNT]);
            assert_eq!(menu.selected(), selected);
            for clockwise in [true, false] {
                menu.scroll(clockwise);
                assert_eq!(menu.selected(), selected);
            }
        }
    }

    #[test]
    fn every_unavailable_app_is_visibly_marked() {
        for selected in 0..APP_COUNT {
            let mut availability = [true; APP_COUNT];
            availability[selected] = false;
            let mut available = LauncherMenu::new([true; APP_COUNT], [None; APP_COUNT]);
            let mut unavailable = LauncherMenu::new(availability, [None; APP_COUNT]);
            for _ in 0..selected {
                available.menu.next();
            }
            while unavailable.selected != selected {
                unavailable.menu.next();
                unavailable.selected = (unavailable.selected + 1) % APP_COUNT;
            }

            let mut available_screen = crate::display_diff::Screen::new();
            let mut unavailable_screen = crate::display_diff::Screen::new();
            available.draw(&mut available_screen).unwrap();
            unavailable.draw(&mut unavailable_screen).unwrap();
            assert_ne!(
                available_screen.data(),
                unavailable_screen.data(),
                "slot {selected}"
            );
        }
    }

    #[test]
    fn truncates_titles_and_preserves_unavailable_marker() {
        assert_eq!(
            display_title("A VERY LONG APPLICATION NAME", true),
            "A VERY LONG APP"
        );
        assert_eq!(
            display_title("A VERY LONG APPLICATION NAME", false),
            "A VERY LO (N/A)"
        );
        assert_eq!(display_title("CAT", false), "CAT (N/A)");
    }

    #[test]
    fn menu_uses_metadata_from_each_slot_and_unknown_icons_fall_back() {
        let mut metadata = [None; APP_COUNT];
        metadata[0] = Some(AppMetadata::new("CAT", icon::CAT));
        metadata[1] = Some(AppMetadata::new("CAT", 255));
        let known = LauncherMenu::new([true; APP_COUNT], metadata);
        let mut fallback_metadata = metadata;
        fallback_metadata[0] = metadata[1];
        let fallback = LauncherMenu::new([true; APP_COUNT], fallback_metadata);
        let mut known_screen = crate::display_diff::Screen::new();
        let mut fallback_screen = crate::display_diff::Screen::new();
        known.draw(&mut known_screen).unwrap();
        fallback.draw(&mut fallback_screen).unwrap();
        assert_ne!(known_screen.data(), fallback_screen.data());

        let mut other_unknown = fallback_metadata;
        other_unknown[0] = Some(AppMetadata::new("CAT", 0));
        let generic = LauncherMenu::new([true; APP_COUNT], other_unknown);
        let mut generic_screen = crate::display_diff::Screen::new();
        generic.draw(&mut generic_screen).unwrap();
        assert_eq!(fallback_screen.data(), generic_screen.data());

        let mut relocated = [None; APP_COUNT];
        relocated[3] = metadata[0];
        let mut relocated_menu = LauncherMenu::new([true; APP_COUNT], relocated);
        for _ in 0..3 {
            relocated_menu.scroll(false);
        }
        assert_eq!(relocated_menu.selected(), 3);
    }
}
