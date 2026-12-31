const TRANSITIONS_PER_DETENT: i8 = 3;
const QUADRATURE_TRANSITIONS: [i8; 16] = [0, -1, 1, 0, 1, 0, 0, -1, -1, 0, 0, 1, 0, 1, -1, 0];

pub struct EncoderNavigation {
    previous_state: u8,
    accumulated_transitions: i8,
}

impl EncoderNavigation {
    pub fn new(a: bool, b: bool) -> Self {
        Self {
            previous_state: (u8::from(a) << 1) | u8::from(b),
            accumulated_transitions: 0,
        }
    }

    /// Returns the direction at a detent: `true` for clockwise, `false` for counterclockwise.
    pub fn update(&mut self, a: bool, b: bool) -> Option<bool> {
        let current_state = (u8::from(a) << 1) | u8::from(b);
        let transition = usize::from((self.previous_state << 2) | current_state);
        self.accumulated_transitions += QUADRATURE_TRANSITIONS[transition];
        self.previous_state = current_state;
        if self.accumulated_transitions >= TRANSITIONS_PER_DETENT {
            self.accumulated_transitions -= TRANSITIONS_PER_DETENT;
            Some(true)
        } else if self.accumulated_transitions <= -TRANSITIONS_PER_DETENT {
            self.accumulated_transitions += TRANSITIONS_PER_DETENT;
            Some(false)
        } else {
            None
        }
    }
}

/// Moves one page without wrapping. Requires `page < page_count`.
pub fn scroll(page: usize, page_count: usize, clockwise: bool) -> usize {
    if clockwise {
        page.saturating_add(1).min(page_count - 1)
    } else {
        page.saturating_sub(1)
    }
}
