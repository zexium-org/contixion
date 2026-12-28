//! 根の面の存在遷移 (開閉アニメーション)。

use super::*;

impl MenuState {
    /// モーション設定を与える。縮小設定では開閉が即時になる。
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

    /// 論理的に開いているか。トリガーの `aria-expanded` に対応し、即時に切り替わる。
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.presence.is_open()
    }

    /// 面を描くべきか。退場の完了までは真。
    #[must_use]
    pub fn is_present(&self) -> bool {
        self.presence.is_present()
    }

    /// 退場の途中か。レイヤーを残す判定に使う。
    #[must_use]
    pub fn is_exiting(&self) -> bool {
        self.presence.is_exiting()
    }

    /// 表示の進行率 `0.0..=1.0`。
    #[must_use]
    pub fn presence_value(&self) -> f32 {
        self.presence.value()
    }

    /// 論理開閉 `open` をホストが直接書き換えた場合の実効進行率。
    /// 静止状態からの直接代入は即時反映する。
    #[must_use]
    pub fn presence_value_for(&self, open: bool) -> f32 {
        self.presence.effective_value(open)
    }

    /// 開閉の遷移中か。内蔵スクロールの滑走中も含む。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.presence.is_animating() || self.scroll.animating()
    }

    /// 時間を進める。開閉遷移と内蔵スクロールの両方を進め、まだ進行中なら真を返す。
    pub fn tick(&mut self, dt: Duration) -> bool {
        let presence = self.presence.advance(dt);
        let scroll = self.scroll.tick(dt);
        presence || scroll
    }

    /// 開閉を切り替える。ホストの開閉に合わせて呼ぶ。
    pub fn set_open(&mut self, open: bool) {
        self.presence.set_open(open);
    }

    /// 遷移なしで開閉状態へ寄せる。初期状態の指定に使う。
    pub fn snap_open(&mut self, open: bool) {
        self.presence.snap(open);
    }
}
