use alloc::{format, string::String};
use app_common::app_metadata::{AppMetadata, Icon};
use embedded_graphics::{pixelcolor::BinaryColor, prelude::DrawTarget};
use little_weirdo_gui::{DrawItem, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable, menu::Menu};

pub const APP_COUNT: usize = 6;

pub struct LauncherMenu {
    menu: Menu<Icon>,
    selected: usize,
}

impl LauncherMenu {
    pub fn new(metadata: [Option<AppMetadata>; APP_COUNT]) -> Self {
        let mut menu = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
        for (index, metadata) in metadata.into_iter().enumerate() {
            let (title, icon) = match metadata {
                Some(info) => (display_title(info.name()), info.icon()),
                None => (format!("APP {} (N/A)", index + 1), Icon::Default),
            };
            menu.add(
                title,
                icon,
                NO_MENU_EVENT.clone(),
                NO_ACTIVITY_EVENT.clone(),
            );
        }
        Self { menu, selected: 0 }
    }

    pub fn scroll(&mut self, clockwise: bool) {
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

fn display_title(name: &str) -> String {
    name.chars().take(15).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use little_weirdo_gui::MAPPING_SIGNAL;

    fn apps(available: [bool; APP_COUNT]) -> [Option<AppMetadata>; APP_COUNT] {
        available.map(|available| available.then(|| AppMetadata::new("CAT", Icon::Cat)))
    }

    #[test]
    fn scrolling_visits_every_slot_and_tracks_the_highlight() {
        for availability in [
            [true; APP_COUNT],
            [false, true, false, false, true, false],
            [false; APP_COUNT],
        ] {
            let mut menu = LauncherMenu::new(apps(availability));
            assert_eq!(menu.selected(), 0);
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
        }
    }

    #[test]
    fn every_unavailable_app_is_visibly_marked() {
        for selected in 0..APP_COUNT {
            let mut availability = [true; APP_COUNT];
            availability[selected] = false;
            let mut available = LauncherMenu::new(apps([true; APP_COUNT]));
            let mut unavailable = LauncherMenu::new(apps(availability));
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
    fn truncates_titles() {
        assert_eq!(
            display_title("A VERY LONG APPLICATION NAME"),
            "A VERY LONG APP"
        );
        assert_eq!(display_title("CAT"), "CAT");
    }

    #[test]
    fn empty_slots_use_default_icon() {
        let menu = LauncherMenu::new([None; APP_COUNT]);
        let mut expected = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
        for index in 0..APP_COUNT {
            expected.add(
                format!("APP {} (N/A)", index + 1),
                Icon::Default,
                NO_MENU_EVENT.clone(),
                NO_ACTIVITY_EVENT.clone(),
            );
        }
        let mut actual_screen = crate::display_diff::Screen::new();
        let mut expected_screen = crate::display_diff::Screen::new();
        menu.draw(&mut actual_screen).unwrap();
        expected.draw(&mut expected_screen).unwrap();
        assert_eq!(actual_screen.data(), expected_screen.data());
    }

    #[test]
    fn menu_uses_metadata_from_each_slot() {
        let mut relocated = [None; APP_COUNT];
        relocated[3] = Some(AppMetadata::new("CAT", Icon::Cat));
        let mut relocated_menu = LauncherMenu::new(relocated);
        for _ in 0..3 {
            relocated_menu.scroll(false);
        }
        assert_eq!(relocated_menu.selected(), 3);
    }
}
