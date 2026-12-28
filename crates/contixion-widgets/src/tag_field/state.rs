use std::ops::Deref;

use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_design_data::components::TagFieldOptions;
use contixion_input::TextInputState;

use crate::common::{Size, token_length};
use crate::tags::TagsState;
use crate::tokens::Scale;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TagFieldState {
    pub(super) options: TagFieldOptions,
    pub tags: TagsState,
    pub input: TextInputState,
    pub placeholder: String,
    pub label: Option<String>,
    pub description: Option<String>,
    pub hovered: bool,
    pub focused: bool,
    /// 候補が開いているか。
    pub open: bool,
    /// 候補の文言の全件。絞り込みは `matches` が行う。
    pub suggestions: Vec<String>,
    /// 指している候補。`matches` の中の位置。
    pub focused_suggestion: Option<usize>,
}

impl Deref for TagFieldState {
    type Target = TagFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl TagFieldState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_tag(mut self, label: impl Into<String>) -> Self {
        self.tags = self.tags.with_item(label, true);
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.options.size = size.into();
        self.tags = self.tags.with_size(size);
        self
    }

    pub(super) fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    /// SDD の欄の役割は `combobox`。
    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }

    /// `aria-expanded` に対応する候補の開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "listbox"
    }

    #[must_use]
    pub const fn aria(&self) -> crate::view::Aria {
        crate::view::Aria::new(Role::ComboBox)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Listbox)
    }

    #[must_use]
    pub fn accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.aria().accesskit_node(popup)
    }

    #[must_use]
    pub fn with_suggestion(mut self, label: impl Into<String>) -> Self {
        self.suggestions.push(label.into());
        self
    }

    /// 並ぶ候補の添字 (`suggestions` の添字)。入力を含むもの (大文字・小文字は区別しない。
    /// 入力が空なら全部) のうち、既にタグになっているものを除く。
    #[must_use]
    pub fn matches(&self) -> Vec<usize> {
        let query = self.input.text.trim().to_lowercase();
        self.suggestions
            .iter()
            .enumerate()
            .filter(|(_, label)| {
                (query.is_empty() || label.to_lowercase().contains(&query))
                    && !self.tags.items.iter().any(|tag| &tag.label == *label)
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// 候補へ 1 つ移る。端では止まる (SDD `traversal.wrap` は偽)。
    pub(super) fn step_suggestion(&mut self, forward: bool) {
        let count = self.matches().len();
        if count == 0 {
            self.focused_suggestion = None;
            return;
        }
        self.focused_suggestion = Some(match (forward, self.focused_suggestion) {
            (true, Some(index)) => index.saturating_add(1).min(count - 1),
            (true, None) => 0,
            (false, Some(index)) => index.saturating_sub(1),
            (false, None) => count - 1,
        });
    }

    /// 欄の最小の高さ (`tag-field-minimum-height-*`)。
    #[must_use]
    pub fn min_height(&self, scale: Scale) -> f32 {
        let step = self.step();
        token_length(
            step.pick([
                "tag-field-minimum-height-small",
                "tag-field-minimum-height-medium",
                "tag-field-minimum-height-large",
                "tag-field-minimum-height-large",
            ]),
            scale,
            step.pick([32.0, 40.0, 48.0, 48.0]),
        )
    }

    /// 欄の既定の幅 (`tag-field-default-width-*`)。
    #[must_use]
    pub fn default_width(&self, scale: Scale) -> f32 {
        let step = self.step();
        token_length(
            step.pick([
                "tag-field-default-width-small",
                "tag-field-default-width-medium",
                "tag-field-default-width-large",
                "tag-field-default-width-large",
            ]),
            scale,
            step.pick([240.0, 300.0, 360.0, 360.0]),
        )
    }
}
