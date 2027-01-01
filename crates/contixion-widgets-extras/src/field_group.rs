//! `FieldGroup` (SWC). Gaps are not in the tokens (D7); values come from SWC CSS.

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::view::View;
use contixion_widgets::HelpTextState;

const HORIZONTAL_GAP: f32 = 16.0;
const VERTICAL_GAP: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldGroupLayout {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldGroupState {
    pub layout: FieldGroupLayout,
    pub help_text: Option<String>,
}

impl FieldGroupState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_layout(mut self, layout: FieldGroupLayout) -> Self {
        self.layout = layout;
        self
    }

    #[must_use]
    pub fn with_help_text(mut self, text: impl Into<String>) -> Self {
        self.help_text = Some(text.into());
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, fields: Vec<View>) -> View {
        let group = match self.layout {
            FieldGroupLayout::Vertical => View::column().gap(VERTICAL_GAP),
            FieldGroupLayout::Horizontal => View::row().gap(HORIZONTAL_GAP).align_center(),
        }
        .with_all(fields);
        View::column().gap(VERTICAL_GAP).with(group).with_all(
            self.help_text
                .as_deref()
                .map(|text| HelpTextState::new(text).view(theme, scale)),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldGroupAction {
    SetLayout(FieldGroupLayout),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FieldGroup;

impl Reducer for FieldGroup {
    type State = FieldGroupState;
    type Action = FieldGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let FieldGroupAction::SetLayout(layout) = action;
        state.layout = layout;
        Effect::none()
    }
}
