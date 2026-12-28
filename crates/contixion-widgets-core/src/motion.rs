//! モーション基盤。イージング、補間、時間駆動の遷移。
//!
//! ウィジェットは状態遷移の開始時に [`Tween`] を作り、フレームごとに
//! 経過時間を [`Tween::advance`] へ渡して現在値を描画に使う。
//! [`MotionPreference::Reduced`] では遷移は即時完了し、最終値だけが残る。

use std::time::Duration;

/// 入場 (開く・現れる) の標準時間。
pub const ENTER_DURATION: Duration = Duration::from_millis(200);
/// 退場 (閉じる・消える) の標準時間。入場より短い。
pub const EXIT_DURATION: Duration = Duration::from_millis(150);
/// 状態遷移 (hover・押下・切替) の標準時間。
pub const TRANSITION_DURATION: Duration = Duration::from_millis(200);
/// 強調 (大きな移動・拡大) の標準時間。
pub const EMPHASIS_DURATION: Duration = Duration::from_millis(300);
/// ローディング表示の1周期。
pub const LOADING_DURATION: Duration = Duration::from_millis(1000);

/// 遷移の役割。標準時間を引くための分類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionRole {
    /// 入場。
    Enter,
    /// 退場。
    Exit,
    /// 状態遷移。
    Transition,
    /// 強調。
    Emphasis,
    /// ローディング周期。
    Loading,
}

impl MotionRole {
    /// 役割の標準時間。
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

/// 利用者のモーション設定。OS の reduced-motion に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MotionPreference {
    /// 通常どおりアニメーションする。
    #[default]
    Full,
    /// 遷移を即時完了させ、最終状態だけを表示する。
    Reduced,
}

impl MotionPreference {
    /// 縮小設定かどうか。
    #[must_use]
    pub const fn is_reduced(self) -> bool {
        matches!(self, Self::Reduced)
    }

    /// 設定を反映した実効時間。[`Self::Reduced`] では常にゼロ。
    #[must_use]
    pub const fn effective_duration(self, duration: Duration) -> Duration {
        match self {
            Self::Full => duration,
            Self::Reduced => Duration::ZERO,
        }
    }

    /// 役割の標準時間に設定を反映した実効時間。
    #[must_use]
    pub const fn role_duration(self, role: MotionRole) -> Duration {
        self.effective_duration(role.duration())
    }

    /// 環境変数の値から設定を読む。`1`/`true`/`yes`/`on` (大小無視) は
    /// [`Self::Reduced`]、それ以外 (未設定含む) は [`Self::Full`]。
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

    /// 環境変数 `CONTIXION_REDUCED_MOTION` から設定を読む。
    /// OS の reduced-motion 照会が無い間の入り口。
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_env_value(std::env::var("CONTIXION_REDUCED_MOTION").ok().as_deref())
    }

    /// ローディング周期の位相 (周回 `0.0..1.0`)。[`Self::Reduced`] では常に `0.0` で静止する。
    #[must_use]
    pub fn loading_phase(self, elapsed: Duration) -> f32 {
        if self.is_reduced() {
            return 0.0;
        }
        (elapsed.as_secs_f32() / LOADING_DURATION.as_secs_f32()).rem_euclid(1.0)
    }
}

/// イージング曲線。入力は正規化時間 `0.0..=1.0`、出力は進行率。
///
/// 既定曲線は Material 3 のモーショントークンに準じる。
/// `CubicBezier` の `x1`/`x2` は `0.0..=1.0` に丸められ、
/// `y1`/`y2` は範囲外も許す (行き過ぎ・跳ね返り)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Easing {
    /// 等速。
    Linear,
    /// ゆっくり始まり速く終わる。`cubic-bezier(0.42, 0, 1, 1)`。
    EaseIn,
    /// 速く始まりゆっくり終わる。`cubic-bezier(0, 0, 0.58, 1)`。
    EaseOut,
    /// 両端がゆっくり。`cubic-bezier(0.42, 0, 0.58, 1)`。
    EaseInOut,
    /// 標準。`cubic-bezier(0.2, 0, 0, 1)`。
    #[default]
    Standard,
    /// 減速して止まる。入場向け。`cubic-bezier(0, 0, 0, 1)`。
    Decelerate,
    /// 加速して去る。退場向け。`cubic-bezier(0.3, 0, 1, 1)`。
    Accelerate,
    /// 任意の3次ベジェ曲線。制御点は `(x1, y1)` と `(x2, y2)`。
    CubicBezier {
        /// 第1制御点の x。
        x1: f32,
        /// 第1制御点の y。
        y1: f32,
        /// 第2制御点の x。
        x2: f32,
        /// 第2制御点の y。
        y2: f32,
    },
}

impl Easing {
    /// 正規化時間 `t` に対する進行率。`t` は `0.0..=1.0` に丸められ、
    /// 端点では厳密に `0.0` / `1.0` を返す。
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

/// 3次ベジェ曲線で `x(u) = t` を解き `y(u)` を返す。
/// Newton 法で解き、収束しない場合は二分法へ落とす。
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

/// 線形補間できる値。`t` は進行率で、通常 `0.0..=1.0`。
pub trait Lerp: Copy {
    /// `self` から `to` へ進行率 `t` で補間する。
    #[must_use]
    fn lerp(self, to: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, to: Self, t: f32) -> Self {
        self + (to - self) * t
    }
}

/// RGBA 色 `[f32; 4]` の成分ごとの補間。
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

/// 2次元ベクトル `[f32; 2]` の成分ごとの補間。
impl Lerp for [f32; 2] {
    fn lerp(self, to: Self, t: f32) -> Self {
        [self[0].lerp(to[0], t), self[1].lerp(to[1], t)]
    }
}

/// `from` から `to` への時間駆動の遷移。
///
/// フレームごとに [`Self::advance`] で経過時間を進め、
/// [`Self::value`] を描画に使う。時間ゼロの遷移は生成時点で完了している。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween<T> {
    from: T,
    to: T,
    duration: Duration,
    easing: Easing,
    elapsed: Duration,
}

impl<T: Lerp> Tween<T> {
    /// 遷移を作る。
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

    /// モーション設定を反映して遷移を作る。
    /// [`MotionPreference::Reduced`] では即時完了する。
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

    /// 役割の標準時間で遷移を作る。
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

    /// 経過時間を進める。完了していれば真を返す。
    pub fn advance(&mut self, dt: Duration) -> bool {
        self.elapsed = self.elapsed.saturating_add(dt).min(self.duration);
        self.is_finished()
    }

    /// 現在値。完了後は `to` と厳密に一致する。
    #[must_use]
    pub fn value(&self) -> T {
        if self.is_finished() {
            return self.to;
        }
        self.from.lerp(self.to, self.easing.apply(self.progress()))
    }

    /// 目標を差し替える。現在値を起点にするため、値は連続に保たれる。
    pub fn retarget(&mut self, to: T, duration: Duration) {
        self.from = self.value();
        self.to = to;
        self.duration = duration;
        self.elapsed = Duration::ZERO;
    }

    /// モーション設定を反映して目標を差し替える。
    /// [`MotionPreference::Reduced`] では即時完了する。
    pub fn retarget_with_preference(
        &mut self,
        to: T,
        duration: Duration,
        preference: MotionPreference,
    ) {
        self.retarget(to, preference.effective_duration(duration));
    }

    /// 完了したかどうか。
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    /// 進行中かどうか。再描画周期が要るかの判定に使う。
    #[must_use]
    pub fn is_running(&self) -> bool {
        !self.is_finished()
    }

    /// 生の進行率 `0.0..=1.0`。時間ゼロでは `1.0`。
    #[must_use]
    pub fn progress(&self) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        (self.elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// イージング適用後の進行率。
    #[must_use]
    pub fn eased_progress(&self) -> f32 {
        self.easing.apply(self.progress())
    }

    /// 起点の値。
    #[must_use]
    pub const fn from(&self) -> T {
        self.from
    }

    /// 目標の値。
    #[must_use]
    pub const fn to(&self) -> T {
        self.to
    }

    /// 遷移の総時間。
    #[must_use]
    pub const fn duration(&self) -> Duration {
        self.duration
    }

    /// 経過時間。
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// イージング曲線。
    #[must_use]
    pub const fn easing(&self) -> Easing {
        self.easing
    }
}

/// 複数の遷移をまとめて `dt` 進める。まだ進行中のものがあれば真を返す。
/// アプリの `tick` から状態群へ時間を流し、`animating` 判定に使う転送ヘルパー。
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
