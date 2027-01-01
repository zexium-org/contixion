use super::*;

/// Weighted blend between endpoints, for values resolved only at draw time (e.g. colors).
/// Retargeting starts from the current weights, which always sum to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct BlendTransition<T> {
    base: Vec<(T, f32)>,
    target: T,
    tween: Tween<f32>,
    preference: MotionPreference,
}

impl<T: Copy + PartialEq> BlendTransition<T> {
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            base: vec![(initial, 1.0)],
            target: initial,
            tween: Tween::new(1.0, 1.0, Duration::ZERO, Easing::Standard),
            preference: MotionPreference::Full,
        }
    }

    #[must_use]
    pub const fn target(&self) -> T {
        self.target
    }

    #[must_use]
    pub fn weights(&self) -> Vec<(T, f32)> {
        if !self.tween.is_running() {
            return vec![(self.target, 1.0)];
        }
        let p = self.tween.value().clamp(0.0, 1.0);
        let mut out: Vec<(T, f32)> = Vec::with_capacity(self.base.len() + 1);
        for &(endpoint, weight) in &self.base {
            push_weight(&mut out, endpoint, weight * (1.0 - p));
        }
        push_weight(&mut out, self.target, p);
        out.retain(|&(_, weight)| weight > 0.0);
        out
    }

    pub fn set(&mut self, target: T, duration: Duration, easing: Easing) {
        if target == self.target {
            return;
        }
        let duration = self.preference.effective_duration(duration);
        if duration.is_zero() {
            self.snap(target);
            return;
        }
        self.base = self.weights();
        self.target = target;
        self.tween = Tween::new(0.0, 1.0, duration, easing);
    }

    pub fn snap(&mut self, target: T) {
        self.base = vec![(target, 1.0)];
        self.target = target;
        self.tween = Tween::new(1.0, 1.0, Duration::ZERO, Easing::Standard);
    }

    pub fn advance(&mut self, dt: Duration) -> bool {
        self.tween.advance(dt);
        self.is_animating()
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
            self.snap(self.target);
        }
    }
}

impl<T: Copy + PartialEq + Default> Default for BlendTransition<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

fn push_weight<T: PartialEq>(out: &mut Vec<(T, f32)>, endpoint: T, weight: f32) {
    if let Some(entry) = out.iter_mut().find(|(e, _)| *e == endpoint) {
        entry.1 += weight;
    } else {
        out.push((endpoint, weight));
    }
}
