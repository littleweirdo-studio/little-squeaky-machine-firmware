const DEBOUNCE_US: u64 = 5_000;

pub struct ReturnButton {
    armed: bool,
    pressed_since: Option<u64>,
}

impl ReturnButton {
    pub fn new() -> Self {
        Self {
            armed: false,
            pressed_since: None,
        }
    }

    pub fn update(&mut self, pressed: bool, now_us: u64) -> bool {
        if !pressed {
            self.armed = true;
            self.pressed_since = None;
            return false;
        }
        if !self.armed {
            return false;
        }
        let start = *self.pressed_since.get_or_insert(now_us);
        if now_us.saturating_sub(start) < DEBOUNCE_US {
            return false;
        }
        self.armed = false;
        self.pressed_since = None;
        true
    }
}
