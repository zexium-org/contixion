//! `FieldState` (SDD `field`): wraps `field-label`, body and `help-text`.

use accesskit::Role;

use crate::common::Size;
use crate::labelled::{Caption, labelled};
use crate::tokens::{Scale, Theme};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldState {
    pub label: Option<String>,
    pub description: Option<String>,
    pub error_message: Option<String>,
    pub size: Size,
    pub required: bool,
    pub invalid: bool,
    pub disabled: bool,
    pub side: bool,
}

impl FieldState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn with_error(mut self, message: impl Into<String>) -> Self {
        self.error_message = Some(message.into());
        self.invalid = true;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }

    #[must_use]
    pub const fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    #[must_use]
    pub const fn label_beside(mut self) -> Self {
        self.side = true;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    pub(crate) fn caption(&self) -> Caption<'_> {
        Caption {
            label: self.label.as_deref(),
            hide_label: false,
            side: self.side,
            required: self.required,
            disabled: self.disabled,
            invalid: self.invalid,
            size: self.size,
            description: self.description.as_deref(),
            error_message: self.error_message.as_deref(),
        }
    }

    #[must_use]
    pub fn view(&self, body: View, theme: Theme, scale: Scale) -> View {
        labelled(&self.caption(), body, theme, scale)
    }
}
