use super::*;

/// 開閉する面の存在遷移。論理的な開閉 (`open`) は即時に切り替わり、
/// 表示の進行率 `0.0..=1.0` が入場・退場の時間で追随する。
///
/// 退場中 (`open == false` でも進行率が正) は面を残し、完了で消える。
/// 逆向きへの切替は現在値から連続に反転する。時間は残り距離に比例する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Presence {
    open: bool,
    tween: Tween<f32>,
    preference: MotionPreference,
}

impl Presence {
    /// `open` の状態で静止した存在遷移。
    #[must_use]
    pub const fn new(open: bool) -> Self {
        let value = if open { 1.0 } else { 0.0 };
        Self {
            open,
            tween: Tween::new(value, value, Duration::ZERO, Easing::Standard),
            preference: MotionPreference::Full,
        }
    }

    /// 閉じた状態で静止した存在遷移。
    #[must_use]
    pub const fn closed() -> Self {
        Self::new(false)
    }

    /// 開いた状態で静止した存在遷移。
    #[must_use]
    pub const fn open() -> Self {
        Self::new(true)
    }

    /// 論理的な開閉。`aria-expanded` 等はこちらを即時に反映する。
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// 表示の進行率 `0.0..=1.0`。不透明度と微小な位置ずれに使う。
    #[must_use]
    pub fn value(&self) -> f32 {
        self.tween.value().clamp(0.0, 1.0)
    }

    /// 面を描くべきか。退場の完了までは真。
    #[must_use]
    pub fn is_present(&self) -> bool {
        self.open || self.value() > 0.0
    }

    /// 退場の途中か。レイヤーを残す判定に使う。
    #[must_use]
    pub fn is_exiting(&self) -> bool {
        !self.open && self.value() > 0.0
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

    /// モーション設定を差し替える。縮小設定では目標へ即時に寄せる。
    pub fn set_preference(&mut self, preference: MotionPreference) {
        self.preference = preference;
        if preference.is_reduced() {
            self.snap(self.open);
        }
    }

    /// 開閉を切り替える。現在値から連続に遷移する。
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

    /// 遷移なしで `open` の状態へ寄せる。初期状態の指定に使う。
    pub fn snap(&mut self, open: bool) {
        self.open = open;
        let value = if open { 1.0 } else { 0.0 };
        self.tween = Tween::new(value, value, Duration::ZERO, Easing::Standard);
    }

    /// 経過時間を進める。まだ遷移中なら真を返す。
    pub fn advance(&mut self, dt: Duration) -> bool {
        self.tween.advance(dt);
        self.is_animating()
    }

    /// 論理開閉 `open` を外側が直接書き換えた場合の実効進行率。
    ///
    /// 遷移を経ない直接代入 (静止状態からの反転) は即時反映し、
    /// 遷移中の値はそのまま使う。既存の静止描画を変えないための互換経路。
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

    /// 論理開閉 `open` に対する実効の存在判定。[`Self::effective_value`] 参照。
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
