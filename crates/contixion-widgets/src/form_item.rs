//! `FormItemState` (SDD `form-item`).

use accesskit::Role;

use crate::common::{Size, length_of};
use crate::field::FieldState;
use crate::tokens::{Scale, Theme, TokenName};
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
    pub fn with_field(mut self, field: FieldState) -> Self {
        self.field = field;
        self
    }

    #[must_use]
    pub fn spacing(&self, scale: Scale) -> f32 {
        length_of(
            self.field.size.pick([
                TokenName::FormItemGapSmall,
                TokenName::FormItemGapMedium,
                TokenName::FormItemGapLarge,
                TokenName::FormItemGapExtraLarge,
            ]),
            scale,
        )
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
            .margin(0.0, 0.0, 0.0, self.spacing(scale))
            .with(self.field.view(body, theme, scale))
    }
}
