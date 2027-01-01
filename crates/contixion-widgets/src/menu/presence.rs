use super::*;

impl MenuState {
    #[must_use]
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.presence.set_preference(preference);
        self
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.presence.set_preference(preference);
        self.scroll.set_motion_preference(preference);
    }

    #[must_use]
    pub const fn motion_preference(&self) -> MotionPreference {
        self.presence.preference()
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.presence.is_open()
    }

    #[must_use]
    pub fn is_present(&self) -> bool {
        self.presence.is_present()
    }

    #[must_use]
    pub fn is_exiting(&self) -> bool {
        self.presence.is_exiting()
    }

    #[must_use]
    pub fn presence_value(&self) -> f32 {
        self.presence.value()
    }

    #[must_use]
    pub fn presence_value_for(&self, open: bool) -> f32 {
        self.presence.effective_value(open)
    }

    #[must_use]
    pub fn animating(&self) -> bool {
        self.presence.is_animating() || self.scroll.animating()
    }

    pub fn tick(&mut self, dt: Duration) -> bool {
        let presence = self.presence.advance(dt);
        let scroll = self.scroll.tick(dt);
        presence || scroll
    }

    pub fn set_open(&mut self, open: bool) {
        self.presence.set_open(open);
    }

    /// Direct assignment while at rest applies immediately.
    pub fn snap_open(&mut self, open: bool) {
        self.presence.snap(open);
    }
}
