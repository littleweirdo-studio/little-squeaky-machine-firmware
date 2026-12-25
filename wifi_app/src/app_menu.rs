use embedded_graphics::{
    Drawable,
    image::Image,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point},
};
use embedded_icon::NewIcon;
use embedded_icon::mdi::size24px::{Application, InformationOutline, Wifi};
use little_weirdo_gui::{
    DrawItem, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable,
    menu::{Menu, MenuIcon},
};

pub const WPS: usize = 0;
pub const STATUS: usize = 1;
pub const APP_LAUNCHER: usize = 2;

enum AppIcon {
    Wifi,
    Status,
    AppLauncher,
}

impl MenuIcon for AppIcon {
    fn draw<D>(&self, target: &mut D, position: Point) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        match self {
            Self::Wifi => Image::new(&Wifi::new(BinaryColor::Off), position).draw(target),
            Self::Status => {
                Image::new(&InformationOutline::new(BinaryColor::Off), position).draw(target)
            }
            Self::AppLauncher => {
                Image::new(&Application::new(BinaryColor::Off), position).draw(target)
            }
        }
    }
}

pub struct WifiMenu {
    menu: Menu<AppIcon>,
    selected: usize,
}

impl WifiMenu {
    pub fn new() -> Self {
        let mut menu = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
        for (title, icon) in [
            ("WPS", AppIcon::Wifi),
            ("STATUS", AppIcon::Status),
            ("APP LAUNCHER", AppIcon::AppLauncher),
        ] {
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
            self.selected = (self.selected + 2) % 3;
        } else {
            self.menu.next();
            self.selected = (self.selected + 1) % 3;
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
