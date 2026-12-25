use embedded_graphics::{
    Drawable,
    image::Image,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point},
};
use embedded_icon::{
    NewIcon,
    mdi::size24px::{MicrophoneVariant, Numeric4Box, Numeric5Box, Numeric6Box, Piano, SharkFin},
};
use little_weirdo_gui::{
    DrawItem, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable,
    menu::{Menu, MenuIcon},
};

pub const APP_COUNT: usize = 6;

enum AppIcon {
    Synth,
    Sampler,
    Weirdo,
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
            Self::Synth => Image::new(&Piano::new(BinaryColor::Off), position).draw(target),
            Self::Sampler => {
                Image::new(&MicrophoneVariant::new(BinaryColor::Off), position).draw(target)
            }
            Self::Weirdo => Image::new(&SharkFin::new(BinaryColor::Off), position).draw(target),
            Self::App4 => Image::new(&Numeric4Box::new(BinaryColor::Off), position).draw(target),
            Self::App5 => Image::new(&Numeric5Box::new(BinaryColor::Off), position).draw(target),
            Self::App6 => Image::new(&Numeric6Box::new(BinaryColor::Off), position).draw(target),
        }
    }
}

pub struct LauncherMenu {
    menu: Menu<AppIcon>,
    selected: usize,
}

impl LauncherMenu {
    pub fn new(available: [bool; APP_COUNT]) -> Self {
        let mut menu = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
        for ((available_title, unavailable_title, icon), is_available) in [
            ("SYNTH", "SYNTH (N/A)", AppIcon::Synth),
            ("SAMPLER", "SAMPLER (N/A)", AppIcon::Sampler),
            ("WEIRDO", "WEIRDO (N/A)", AppIcon::Weirdo),
            ("APP 4", "APP 4 (N/A)", AppIcon::App4),
            ("APP 5", "APP 5 (N/A)", AppIcon::App5),
            ("APP 6", "APP 6 (N/A)", AppIcon::App6),
        ]
        .into_iter()
        .zip(available)
        {
            let title = if is_available {
                available_title
            } else {
                unavailable_title
            };
            menu.add(
                title.into(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use little_weirdo_gui::MAPPING_SIGNAL;

    #[test]
    fn scrolling_matches_the_synth_menu_and_tracks_the_highlight() {
        let mut menu = LauncherMenu::new([true, true, false, false, false, false]);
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

    #[test]
    fn every_unavailable_app_is_visibly_marked() {
        for selected in 0..APP_COUNT {
            let mut availability = [true; APP_COUNT];
            availability[selected] = false;
            let mut available = LauncherMenu::new([true; APP_COUNT]);
            let mut unavailable = LauncherMenu::new(availability);
            for _ in 0..selected {
                available.scroll(false);
                unavailable.scroll(false);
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
}
