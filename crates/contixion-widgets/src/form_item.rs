//! `FormItemState` (SDD `form-item` 準拠)。`field` を 1 項目として並べ、項目の下に段階別の間隔 (4 / 6 / 6 / 6) を空ける。

use accesskit::Role;

use crate::common::Size;
use crate::field::FieldState;
use crate::tokens::{Scale, Theme};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormItemState {
    pub field: FieldState,
}

impl FormItemState {
    #[must_use]
    pub const fn new(field: FieldState) -> Self {
        Self { field }
    }

    #[must_use]
    pub fn spacing(&self) -> f32 {
        self.field.size.pick([4.0, 6.0, 6.0, 6.0])
    }

    #[must_use]
    pub const fn size(&self) -> Size {
        self.field.size
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view(&self, body: View, theme: Theme, scale: Scale) -> View {
        View::column()
            .margin(0.0, 0.0, 0.0, self.spacing())
            .with(self.field.view(body, theme, scale))
    }
}
