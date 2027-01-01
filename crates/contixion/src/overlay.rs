//! Layer management for overlapping surfaces (menus, popovers).

use contixion_core::Reducer;
use contixion_widgets_extras::{OverlayLayer, OverlayStack, OverlayStackAction, OverlayStackState};

pub struct OverlayHost {
    stack: OverlayStackState,
}

impl OverlayHost {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            stack: OverlayStackState::new(),
        }
    }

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

    pub fn dismiss_outside(&mut self, inside: Option<u32>) -> Vec<u32> {
        let mut closed: Vec<u32> = self.stack.layers().iter().map(|layer| layer.id).collect();
        let _ = OverlayStack.reduce(&mut self.stack, OverlayStackAction::OutsidePress { inside });
        closed.retain(|&id| !self.stack.contains(id));
        closed
    }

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
