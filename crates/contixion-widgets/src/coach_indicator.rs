//! `CoachIndicatorState` (SDD `coach-indicator` 準拠)。コーチマークの対象を囲む輪。
//!
//! 輪の太さ・対象との間隔・角丸の増分は `coach-indicator-{collapsed,expanded}-*`、色は `coach-indicator-color`。
//! 展開した状態の輪は `coach-indicator-opacity` で透かす。対象の寸法は `size-1000` × `size-600`、角丸は `none` のみ。

use accesskit::Role;

use crate::common::{color_of, length_of};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::View;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CoachIndicatorState {
    expanded: bool,
}

impl CoachIndicatorState {
    #[must_use]
    pub const fn new() -> Self {
        Self { expanded: false }
    }

    #[must_use]
    pub const fn with_expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    #[must_use]
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::GenericContainer
    }

    /// 輪の [間隔, 太さ, 角丸の増分] のトークン。
    const fn ring_tokens(self) -> [TokenName; 3] {
        if self.expanded {
            [
                TokenName::CoachIndicatorExpandedGap,
                TokenName::CoachIndicatorExpandedRingThickness,
                TokenName::CoachIndicatorExpandedRingRoundingIncrement,
            ]
        } else {
            [
                TokenName::CoachIndicatorCollapsedGap,
                TokenName::CoachIndicatorCollapsedRingThickness,
                TokenName::CoachIndicatorCollapsedRingRoundingIncrement,
            ]
        }
    }

    /// 対象の外側に、間隔 (内側余白) と太さ (枠線) の輪を置く。寸法は対象と輪の和に自動で決まる。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let [gap, thickness, increment] = self.ring_tokens().map(|token| length_of(token, scale));
        let [red, green, blue, alpha] = color_of(TokenName::CoachIndicatorColor, theme, scale);
        let opacity = if self.expanded {
            length_of(TokenName::CoachIndicatorOpacity, scale)
        } else {
            1.0
        };
        View::boxed()
            .pad_all(gap)
            .radius(increment)
            .border(thickness, [red, green, blue, alpha * opacity])
            .with(View::boxed().size(
                length_of(TokenName::Size1000, scale),
                length_of(TokenName::Size600, scale),
            ))
    }
}
