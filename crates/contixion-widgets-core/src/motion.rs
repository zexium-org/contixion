//! Motion: easing, interpolation and time-driven transitions.
//! With [`MotionPreference::Reduced`], transitions complete immediately.

use std::time::Duration;

pub const ENTER_DURATION: Duration = Duration::from_millis(200);
pub const EXIT_DURATION: Duration = Duration::from_millis(150);
pub const TRANSITION_DURATION: Duration = Duration::from_millis(200);
pub const EMPHASIS_DURATION: Duration = Duration::from_millis(300);
pub const LOADING_DURATION: Duration = Duration::from_millis(1000);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionRole {
    Enter,
    Exit,
    Transition,
    Emphasis,
    Loading,
}

impl MotionRole {
    #[must_use]
    pub const fn duration(self) -> Duration {
        match self {
            Self::Enter => ENTER_DURATION,
            Self::Exit => EXIT_DURATION,
            Self::Transition => TRANSITION_DURATION,
            Self::Emphasis => EMPHASIS_DURATION,
            Self::Loading => LOADING_DURATION,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MotionPreference {
    #[default]
    Full,
    Reduced,
}

impl MotionPreference {
    #[must_use]
    pub const fn is_reduced(self) -> bool {
        matches!(self, Self::Reduced)
    }

    #[must_use]
    pub const fn effective_duration(self, duration: Duration) -> Duration {
        match self {
            Self::Full => duration,
            Self::Reduced => Duration::ZERO,
        }
    }

    #[must_use]
    pub const fn role_duration(self, role: MotionRole) -> Duration {
        self.effective_duration(role.duration())
    }

    #[must_use]
    pub fn from_env_value(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            Some(v)
                if ["1", "true", "yes", "on"]
                    .iter()
                    .any(|word| v.eq_ignore_ascii_case(word)) =>
            {
                Self::Reduced
            }
            _ => Self::Full,
        }
    }

    #[must_use]
    pub fn from_env() -> Self {
        Self::from_env_value(std::env::var("CONTIXION_REDUCED_MOTION").ok().as_deref())
    }

    #[must_use]
    pub fn loading_phase(self, elapsed: Duration) -> f32 {
        if self.is_reduced() {
            return 0.0;
        }
        (elapsed.as_secs_f32() / LOADING_DURATION.as_secs_f32()).rem_euclid(1.0)
    }
}

/// Default curves follow Material 3 motion tokens. `x1`/`x2` are clamped to `0.0..=1.0`;
/// `y1`/`y2` may overshoot.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Easing {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    #[default]
    Standard,
    Decelerate,
    Accelerate,
    CubicBezier {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
}

impl Easing {
    #[must_use]
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        let (x1, y1, x2, y2) = match self {
            Self::Linear => return t,
            Self::EaseIn => (0.42, 0.0, 1.0, 1.0),
            Self::EaseOut => (0.0, 0.0, 0.58, 1.0),
            Self::EaseInOut => (0.42, 0.0, 0.58, 1.0),
            Self::Standard => (0.2, 0.0, 0.0, 1.0),
            Self::Decelerate => (0.0, 0.0, 0.0, 1.0),
            Self::Accelerate => (0.3, 0.0, 1.0, 1.0),
            Self::CubicBezier { x1, y1, x2, y2 } => (x1, y1, x2, y2),
        };
        cubic_bezier(x1.clamp(0.0, 1.0), y1, x2.clamp(0.0, 1.0), y2, t)
    }
}

/// Solves `x(u) = t` with Newton's method, falling back to bisection.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let sample = |a: f32, b: f32, u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
    };
    let slope = |u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * x1 + 6.0 * v * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2)
    };
    let mut u = t;
    for _ in 0..8 {
        let err = sample(x1, x2, u) - t;
        if err.abs() < 1e-6 {
            return sample(y1, y2, u);
        }
        let d = slope(u);
        if d.abs() < 1e-6 {
            break;
        }
        u = (u - err / d).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..32 {
        u = f32::midpoint(lo, hi);
        if sample(x1, x2, u) < t {
            lo = u;
        } else {
            hi = u;
        }
    }
    sample(y1, y2, u)
}

pub trait Lerp: Copy {
    #[must_use]
    fn lerp(self, to: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, to: Self, t: f32) -> Self {
        self + (to - self) * t
    }
}

impl Lerp for [f32; 4] {
    fn lerp(self, to: Self, t: f32) -> Self {
        [
            self[0].lerp(to[0], t),
            self[1].lerp(to[1], t),
            self[2].lerp(to[2], t),
            self[3].lerp(to[3], t),
        ]
    }
}

impl Lerp for [f32; 2] {
    fn lerp(self, to: Self, t: f32) -> Self {
        [self[0].lerp(to[0], t), self[1].lerp(to[1], t)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween<T> {
    from: T,
    to: T,
    duration: Duration,
    easing: Easing,
    elapsed: Duration,
}

impl<T: Lerp> Tween<T> {
    #[must_use]
    pub const fn new(from: T, to: T, duration: Duration, easing: Easing) -> Self {
        Self {
            from,
            to,
            duration,
            easing,
            elapsed: Duration::ZERO,
        }
    }

    #[must_use]
    pub const fn with_preference(
        from: T,
        to: T,
        duration: Duration,
        easing: Easing,
        preference: MotionPreference,
    ) -> Self {
        Self::new(from, to, preference.effective_duration(duration), easing)
    }

    #[must_use]
    pub const fn for_role(
        from: T,
        to: T,
        role: MotionRole,
        easing: Easing,
        preference: MotionPreference,
    ) -> Self {
        Self::new(from, to, preference.role_duration(role), easing)
    }

    pub fn advance(&mut self, dt: Duration) -> bool {
        self.elapsed = self.elapsed.saturating_add(dt).min(self.duration);
        self.is_finished()
    }

    #[must_use]
    pub fn value(&self) -> T {
        if self.is_finished() {
            return self.to;
        }
        self.from.lerp(self.to, self.easing.apply(self.progress()))
    }

    /// Starts from the current value, so the value stays continuous.
    pub fn retarget(&mut self, to: T, duration: Duration) {
        self.from = self.value();
        self.to = to;
        self.duration = duration;
        self.elapsed = Duration::ZERO;
    }

    pub fn retarget_with_preference(
        &mut self,
        to: T,
        duration: Duration,
        preference: MotionPreference,
    ) {
        self.retarget(to, preference.effective_duration(duration));
    }

    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        !self.is_finished()
    }

    #[must_use]
    pub fn progress(&self) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        (self.elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn eased_progress(&self) -> f32 {
        self.easing.apply(self.progress())
    }

    #[must_use]
    pub const fn from(&self) -> T {
        self.from
    }

    #[must_use]
    pub const fn to(&self) -> T {
        self.to
    }

    #[must_use]
    pub const fn duration(&self) -> Duration {
        self.duration
    }

    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    #[must_use]
    pub const fn easing(&self) -> Easing {
        self.easing
    }
}

pub fn advance_tweens<T: Lerp>(tweens: &mut [Tween<T>], dt: Duration) -> bool {
    let mut running = false;
    for tween in tweens {
        running |= !tween.advance(dt);
    }
    running
}

mod blend;
mod presence;

pub use blend::BlendTransition;
pub use presence::Presence;

#[cfg(test)]
mod tests;
