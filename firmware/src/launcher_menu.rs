use embedded_graphics::{
    Drawable,
    image::Image,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point},
};
use embedded_icon::{
    NewIcon, mdi::size24px::{MicrophoneVariant, Numeric2Box, Numeric3Box, Piano, SharkFin},
};
use little_weirdo_gui::{
    DrawItem, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable,
    menu::{Menu, MenuIcon},
};

const APP_COUNT: usize = 3;

enum AppIcon {
    Synth,
    Sampler,
    Weirdo,
}

impl MenuIcon for AppIcon {
    fn draw<D>(&self, target: &mut D, position: Point) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        match self {
            Self::Synth => Image::new(&Piano::new(BinaryColor::Off), position).draw(target),
            Self::Sampler => Image::new(&MicrophoneVariant::new(BinaryColor::Off), position).draw(target),
            Self::Weirdo => Image::new(&SharkFin::new(BinaryColor::Off), position).draw(target),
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
        let mut menu = LauncherMenu::new([true, true, false]);
        for (clockwise, expected) in [(true, 2), (true, 1), (false, 2), (false, 0)] {
            menu.scroll(clockwise);
            assert_eq!(menu.selected(), expected);
            while MAPPING_SIGNAL.try_receive().is_ok() {}
            menu.menu.select();
            assert!(MAPPING_SIGNAL.try_receive().is_ok());
            assert_eq!(MAPPING_SIGNAL.try_receive().unwrap().id as usize, expected);
        }
    }

    #[test]
    fn unavailable_app_is_visibly_marked() {
        let mut available = LauncherMenu::new([true, true, true]);
        let mut unavailable = LauncherMenu::new([true, false, true]);
        available.scroll(false);
        unavailable.scroll(false);

        let mut available_screen = crate::display_diff::Screen::new();
        let mut unavailable_screen = crate::display_diff::Screen::new();
        available.draw(&mut available_screen).unwrap();
        unavailable.draw(&mut unavailable_screen).unwrap();
        assert_ne!(available_screen.data(), unavailable_screen.data());
    }
}
