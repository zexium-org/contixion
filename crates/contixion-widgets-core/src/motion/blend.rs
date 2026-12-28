use super::*;

/// 端点の重み付きブレンド遷移。色のように「値そのものは描画時にしか
/// 決まらないが、状態の組合せは分かる」遷移に使う。
///
/// 端点 `T` (hover/focus/active の組合せ、選択添字など) ごとに重みを持ち、
/// 新しい端点へ移るときは現在の重み分布を起点にするため、遷移の途中で
/// 目標が変わっても表示値は連続に保たれる。描画側は [`Self::weights`] の
/// 各端点の値を重みで合成する。重みの合計は常に 1。
#[derive(Debug, Clone, PartialEq)]
pub struct BlendTransition<T> {
    /// 遷移開始時点の重み分布。合計は 1。
    base: Vec<(T, f32)>,
    /// 遷移先の端点。
    target: T,
    tween: Tween<f32>,
    preference: MotionPreference,
}

impl<T: Copy + PartialEq> BlendTransition<T> {
    /// `initial` の状態で静止した遷移。
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            base: vec![(initial, 1.0)],
            target: initial,
            tween: Tween::new(1.0, 1.0, Duration::ZERO, Easing::Standard),
            preference: MotionPreference::Full,
        }
    }

    /// 遷移先の端点。論理状態はこちらを即時に反映する。
    #[must_use]
    pub const fn target(&self) -> T {
        self.target
    }

    /// 現在の重み分布。静止時は遷移先だけが重み 1 で返る。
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

    /// 遷移先を差し替える。現在の重み分布を起点にするため連続性が保たれる。
    /// 同じ端点への差し替えは、遷移中ならそのまま続行する。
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

    /// 遷移なしで `target` の状態へ寄せる。初期状態の指定に使う。
    pub fn snap(&mut self, target: T) {
        self.base = vec![(target, 1.0)];
        self.target = target;
        self.tween = Tween::new(1.0, 1.0, Duration::ZERO, Easing::Standard);
    }

    /// 経過時間を進める。まだ遷移中なら真を返す。
    pub fn advance(&mut self, dt: Duration) -> bool {
        self.tween.advance(dt);
        self.is_animating()
    }

    /// 遷移中か。再描画周期が要るかの判定に使う。
    #[must_use]
    pub fn is_animating(&self) -> bool {
        self.tween.is_running()
    }

    /// 現在のモーション設定。
    #[must_use]
    pub const fn preference(&self) -> MotionPreference {
        self.preference
    }

    /// モーション設定を差し替える。縮小設定では遷移先へ即時に寄せる。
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

/// 同じ端点があれば重みを合算して追加する。
fn push_weight<T: PartialEq>(out: &mut Vec<(T, f32)>, endpoint: T, weight: f32) {
    if let Some(entry) = out.iter_mut().find(|(e, _)| *e == endpoint) {
        entry.1 += weight;
    } else {
        out.push((endpoint, weight));
    }
}
