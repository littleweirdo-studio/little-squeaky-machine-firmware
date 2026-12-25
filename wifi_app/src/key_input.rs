#[derive(Default)]
pub struct DebouncedKey {
    samples: u8,
    pressed: bool,
}

impl DebouncedKey {
    pub fn update(&mut self, down: bool) -> bool {
        if down {
            self.samples = self.samples.saturating_add(1).min(5);
            if self.samples == 5 && !self.pressed {
                self.pressed = true;
                return true;
            }
        } else {
            self.samples = self.samples.saturating_sub(1);
            if self.samples == 0 {
                self.pressed = false;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_is_debounced_and_fires_once_until_released() {
        let mut key = DebouncedKey::default();
        for _ in 0..4 {
            assert!(!key.update(true));
        }
        assert!(key.update(true));
        for _ in 0..10 {
            assert!(!key.update(true));
        }
        assert!(!key.update(false));
        assert!(!key.update(true));
        for _ in 0..5 {
            assert!(!key.update(false));
        }
        for _ in 0..4 {
            assert!(!key.update(true));
        }
        assert!(key.update(true));
    }

    #[test]
    fn short_bounce_does_not_start_pairing() {
        let mut key = DebouncedKey::default();
        for _ in 0..3 {
            assert!(!key.update(true));
        }
        for _ in 0..3 {
            assert!(!key.update(false));
        }
        for _ in 0..4 {
            assert!(!key.update(true));
        }
        assert!(key.update(true));
    }
}
