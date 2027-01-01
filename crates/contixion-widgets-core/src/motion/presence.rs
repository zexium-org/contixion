use super::*;

/// Presence of an openable surface: `open` switches immediately while progress follows.
/// The surface stays during exit, and reversing is continuous.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Presence {
    open: bool,
    tween: Tween<f32>,
    preference: MotionPreference,
}

impl Presence {
    #[must_use]
    pub const fn new(open: bool) -> Self {
        let value = if open { 1.0 } else { 0.0 };
        Self {
            open,
            tween: Tween::new(value, value, Duration::ZERO, Easing::Standard),
            preference: MotionPreference::Full,
        }
    }

    #[must_use]
    pub const fn closed() -> Self {
        Self::new(false)
    }

    #[must_use]
    pub const fn open() -> Self {
        Self::new(true)
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub fn value(&self) -> f32 {
        self.tween.value().clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn is_present(&self) -> bool {
        self.open || self.value() > 0.0
    }

    #[must_use]
    pub fn is_exiting(&self) -> bool {
        !self.open && self.value() > 0.0
    }

    #[must_use]
    pub fn is_animating(&self) -> bool {
        self.tween.is_running()
    }

    #[must_use]
    pub const fn preference(&self) -> MotionPreference {
        self.preference
    }

    pub fn set_preference(&mut self, preference: MotionPreference) {
        self.preference = preference;
        if preference.is_reduced() {
            self.snap(self.open);
        }
    }

    pub fn set_open(&mut self, open: bool) {
        if self.open == open && !self.tween.is_running() {
            return;
        }
        self.open = open;
        let value = self.value();
        let (target, role, easing) = if open {
            (1.0, MotionRole::Enter, Easing::Decelerate)
        } else {
            (0.0, MotionRole::Exit, Easing::Accelerate)
        };
        let distance = (target - value).abs();
        let duration = role.duration().mul_f32(distance);
        self.tween = Tween::with_preference(value, target, duration, easing, self.preference);
    }

    pub fn snap(&mut self, open: bool) {
        self.open = open;
        let value = if open { 1.0 } else { 0.0 };
        self.tween = Tween::new(value, value, Duration::ZERO, Easing::Standard);
    }

    pub fn advance(&mut self, dt: Duration) -> bool {
        self.tween.advance(dt);
        self.is_animating()
    }

    /// Direct assignment of `open` while at rest applies immediately.
    #[must_use]
    pub fn effective_value(&self, open: bool) -> f32 {
        if open == self.open || self.tween.is_running() {
            self.value()
        } else if open {
            1.0
        } else {
            0.0
        }
    }

    #[must_use]
    pub fn is_present_for(&self, open: bool) -> bool {
        open || self.effective_value(open) > 0.0
    }
}

impl Default for Presence {
    fn default() -> Self {
        Self::closed()
    }
}
