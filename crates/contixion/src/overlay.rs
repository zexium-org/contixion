//! 重なる面 (メニュー・ポップオーバー) の層管理ホスト。

use contixion_core::Reducer;
use contixion_widgets_extras::{OverlayLayer, OverlayStack, OverlayStackAction, OverlayStackState};

/// 開いている層の積み重ねと、外側押下での閉鎖を扱う。
pub struct OverlayHost {
    stack: OverlayStackState,
}

impl OverlayHost {
    #[must_use]
    pub fn new() -> Self {
        Self {
            stack: OverlayStackState::new(),
        }
    }

    /// `(層 id, 開いているか)` を反映する。新しく開いた層は最前面へ置く。
    pub fn sync(&mut self, layers: impl IntoIterator<Item = (u32, bool)>) {
        for (id, open) in layers {
            let contained = self.stack.contains(id);
            if open && !contained {
                let layer = OverlayLayer { id, modal: false };
                let _ = OverlayStack.reduce(&mut self.stack, OverlayStackAction::Open(layer));
            } else if !open && contained {
                let _ = OverlayStack.reduce(&mut self.stack, OverlayStackAction::Close(id));
            }
        }
    }

    /// 層 `inside` の外側が押された。重なりの規則で閉じた層の id を返す。
    pub fn dismiss_outside(&mut self, inside: Option<u32>) -> Vec<u32> {
        let before: Vec<u32> = self.stack.layers().iter().map(|layer| layer.id).collect();
        let _ = OverlayStack.reduce(&mut self.stack, OverlayStackAction::OutsidePress { inside });
        before
            .into_iter()
            .filter(|&id| !self.stack.contains(id))
            .collect()
    }

    /// 最前面の層の id。
    #[must_use]
    pub fn frontmost(&self) -> Option<u32> {
        self.stack.frontmost().map(|layer| layer.id)
    }
}

impl Default for OverlayHost {
    fn default() -> Self {
        Self::new()
    }
}
