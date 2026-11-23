//! `ActionGroup` ウィジェット (SDD 準拠)。`ToggleButtonGroup` と `ActionButtonGroup` (S2) は同じ状態型と Reducer を使い、
//! `selects` の既定値だけが異なる。
//!
//! 項目は `ActionButtonState` (F9)。選択は `Selection<usize>` が所有し、項目の `selected` は描画時に導出する。
//! フォーカスは `focused_index` が所有し、項目の `focused` は描画時に導出する。
//!
//! roving focus: 進行方向のキーで `focused_index` を有効な項目へ移す。端では反対の端へ回る。disabled 項目は飛ばす。
//! 水平は `ArrowRight` / `ArrowLeft`、`vertical` は `ArrowDown` / `ArrowUp`。`Home` / `End` は最初と最後の有効項目。
//!
//! `compact` の外観: 項目間を 0 px にし、隣接する角の丸めを 0 にする。丸めは先頭項目の先端側と末尾項目の終端側だけに残す
//! (`Paint` の角丸は [左上, 右上, 右下, 左下] の 4 値)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    ActionGroupDensity, ActionGroupOptions, ActionGroupOrientation, ActionGroupOverflowMode,
    ActionGroupPart, ActionGroupSelectionMode, ActionGroupSize, ActionGroupSlot,
};
use contixion_input::{Key, Modifiers};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::action_button::{ActionButton, ActionButtonAction, ActionButtonState};
use crate::common::{Size, resolve_length_or};
use crate::selection::{Selection, SelectionAction, SelectionMode};
use crate::view::View;

impl From<Size> for ActionGroupSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<ActionGroupSize> for Size {
    fn from(s: ActionGroupSize) -> Self {
        match s {
            ActionGroupSize::S => Self::S,
            ActionGroupSize::M => Self::M,
            ActionGroupSize::L => Self::L,
            ActionGroupSize::Xl => Self::XL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionGroupState {
    pub options: ActionGroupOptions,
    pub items: Vec<ActionButtonState>,
    pub selection: Selection<usize>,
    pub focused_index: Option<usize>,
    pub size: Size,
    pub compact: bool,
    pub justified: bool,
    pub vertical: bool,
    pub quiet: bool,
    pub emphasized: bool,
    pub disabled: bool,
}

impl Deref for ActionGroupState {
    type Target = ActionGroupOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ActionGroupState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ActionGroupState {
    /// `selects` を指定して作る。SWC の `ActionGroup` の既定は `SelectionMode::None`。
    #[must_use]
    pub fn new(selects: SelectionMode) -> Self {
        let mut opts = ActionGroupOptions::default();
        opts.enable_selection = !matches!(selects, SelectionMode::None);
        Self {
            options: opts,
            items: Vec::new(),
            selection: Selection::new(selects),
            focused_index: None,
            size: Size::M,
            compact: false,
            justified: false,
            vertical: false,
            quiet: false,
            emphasized: false,
            disabled: false,
        }
    }

    /// `ToggleButtonGroup` (S2)。`selects` の既定は `Single` で、選択済みの項目の再押下で解除する
    /// (S2 の `disallowEmptySelection` の既定は偽)。
    #[must_use]
    pub fn toggle_button_group() -> Self {
        let mut group = Self::new(SelectionMode::Single);
        group.selection = Selection::new(SelectionMode::Single).with_single_deselect(true);
        group.options.allows_empty_selection = true;
        group
    }

    /// `ActionButtonGroup` (S2)。選択のないただの並び。
    #[must_use]
    pub fn action_button_group() -> Self {
        Self::new(SelectionMode::None)
    }

    #[must_use]
    pub fn with_item(mut self, item: ActionButtonState) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub const fn with_compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    #[must_use]
    pub const fn with_justified(mut self, justified: bool) -> Self {
        self.justified = justified;
        self
    }

    #[must_use]
    pub const fn with_vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.emphasized = emphasized;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.contains(&index)
    }

    /// 項目間の間隔。`compact` は 0。それ以外は `s` が `spacing-75`、他が `spacing-100`。
    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        if self.compact {
            return 0.0;
        }
        let (name, fallback) = match self.size {
            Size::S => ("spacing-75", 4.0),
            Size::M | Size::L | Size::XL => ("spacing-100", 8.0),
        };
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    /// `selects` に応じたグループの役割。`single` は radiogroup、それ以外は toolbar (SWC)。
    #[must_use]
    pub const fn role(&self) -> Role {
        match self.selection.mode() {
            SelectionMode::Single => Role::RadioGroup,
            SelectionMode::None | SelectionMode::Multiple => Role::Toolbar,
        }
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        self.role()
    }

    /// `selects` に応じた項目の役割。`single` は radio、`multiple` は checkbox、`none` は button (SWC)。
    #[must_use]
    pub const fn item_role(&self) -> Role {
        match self.selection.mode() {
            SelectionMode::Single => Role::RadioButton,
            SelectionMode::Multiple => Role::CheckBox,
            SelectionMode::None => Role::Button,
        }
    }

    /// `compact` の項目の角丸 [左上, 右上, 右下, 左下]。先頭項目の始端側と末尾項目の終端側だけを丸める。
    const fn joined_radii(&self, radius: f32, index: usize, last: usize) -> [f32; 4] {
        let lead = if index == 0 { radius } else { 0.0 };
        let trail = if index == last { radius } else { 0.0 };
        if self.vertical {
            [lead, lead, trail, trail]
        } else {
            [lead, trail, trail, lead]
        }
    }

    fn is_enabled(&self, index: usize) -> bool {
        !self.disabled && self.items.get(index).is_some_and(|item| !item.disabled)
    }

    fn enabled_indexes(&self) -> Vec<usize> {
        (0..self.items.len())
            .filter(|&index| self.is_enabled(index))
            .collect()
    }

    /// `focused_index` から `step` 方向の次の有効項目。`focused_index` が `None` のとき、`Next` は先頭側、`Prev` は末尾側から探す。
    fn neighbor(&self, step: Step) -> Option<usize> {
        let count = self.items.len();
        if count == 0 {
            return None;
        }
        let candidates: Vec<usize> = match (step, self.focused_index) {
            (Step::Next, from) => {
                let start = from.map_or(0, |index| index + 1);
                (0..count).map(|offset| (start + offset) % count).collect()
            }
            (Step::Prev, from) => {
                let start = from.map_or(count - 1, |index| index + count - 1);
                (0..count)
                    .map(|offset| (start + count - offset) % count)
                    .collect()
            }
        };
        candidates.into_iter().find(|&index| self.is_enabled(index))
    }

    fn select(&mut self, index: usize, modifiers: Modifiers) {
        if !self.is_enabled(index) {
            return;
        }
        self.focused_index = Some(index);
        let order = self.enabled_indexes();
        self.selection.apply(
            SelectionAction::Click {
                key: index,
                modifiers,
            },
            &order,
        );
    }

    fn handle_key(&mut self, key: Key) {
        let (next, prev) = if self.vertical {
            (Key::ArrowDown, Key::ArrowUp)
        } else {
            (Key::ArrowRight, Key::ArrowLeft)
        };
        let target = if key == next {
            self.neighbor(Step::Next)
        } else if key == prev {
            self.neighbor(Step::Prev)
        } else {
            match key {
                Key::Home => self.enabled_indexes().first().copied(),
                Key::End => self.enabled_indexes().last().copied(),
                Key::Enter | Key::Character(' ') => {
                    if let Some(index) = self.focused_index {
                        self.select(index, Modifiers::default());
                    }
                    None
                }
                _ => None,
            }
        };
        if let Some(index) = target {
            self.focused_index = Some(index);
        }
    }

    fn forward(&mut self, index: usize, action: ActionButtonAction) {
        match action {
            ActionButtonAction::SetFocused(true) => {
                if self.is_enabled(index) {
                    self.focused_index = Some(index);
                }
            }
            ActionButtonAction::SetFocused(false) => {
                if self.focused_index == Some(index) {
                    self.focused_index = None;
                }
            }
            ActionButtonAction::SetHovered(_) | ActionButtonAction::SetActive(_) => {
                if let Some(item) = self.items.get_mut(index) {
                    let _ = ActionButton.reduce(item, action);
                }
            }
            ActionButtonAction::ToggleSelected | ActionButtonAction::Click => {}
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Next,
    Prev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionGroupAction {
    /// 項目の hover / active / focus。選択に関わる `ToggleSelected` と `Click` は無視する。
    Item {
        index: usize,
        action: ActionButtonAction,
    },
    /// 項目の押下。選択規則は `SelectionAction::Click`。
    Select {
        index: usize,
        modifiers: Modifiers,
    },
    SelectAll,
    Clear,
    Key(Key),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionGroup;

impl Reducer for ActionGroup {
    type State = ActionGroupState;
    type Action = ActionGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }
        match action {
            ActionGroupAction::Item { index, action } => state.forward(index, action),
            ActionGroupAction::Select { index, modifiers } => state.select(index, modifiers),
            ActionGroupAction::SelectAll => {
                let order = state.enabled_indexes();
                state.selection.apply(SelectionAction::SelectAll, &order);
            }
            ActionGroupAction::Clear => {
                let order = state.enabled_indexes();
                state.selection.apply(SelectionAction::Clear, &order);
            }
            ActionGroupAction::Key(key) => state.handle_key(key),
        }
        Effect::none()
    }
}

impl ActionGroupState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let last = self.items.len().saturating_sub(1);
        let items = self.items.iter().enumerate().map(|(index, item)| {
            let mut button = item.clone();
            button.size = self.size.into();
            button.quiet = self.quiet;
            button.emphasized = self.emphasized;
            button.selected = self.selection.contains(&index);
            button.focused = self.focused_index == Some(index);
            button.disabled |= self.disabled;
            let radius = button.corner_radius(scale);
            let mut view = button.view(theme, scale);
            if self.justified {
                view = view.grow(1.0);
            }
            if self.compact && !self.quiet {
                view = view.radii(self.joined_radii(radius, index, last));
            }
            view
        });
        let group = if self.vertical {
            View::column()
        } else {
            View::row()
        }
        .target(ActionGroupPart::Container as u32);
        let group = group.gap(self.gap(scale)).with_all(items);
        if self.justified {
            group.grow(1.0)
        } else {
            group
        }
    }
}
