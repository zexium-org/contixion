//! `FieldGroup` ウィジェット (SWC)。関連する入力欄を縦または横に並べ、末尾に補助文を置く。
//!
//! 欄どうしの間隔は tokens にない (D7)。SWC の CSS の値を `HORIZONTAL_GAP` と `VERTICAL_GAP` に持つ。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme};

use crate::help_text::HelpTextState;
use crate::view::View;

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

    /// `fields` を並べ、補助文があれば末尾に置く。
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
