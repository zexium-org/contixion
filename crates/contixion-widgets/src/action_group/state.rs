use std::ops::{Deref, DerefMut};

use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::Reducer;
use contixion_design_data::components::{
    ActionGroupDensity, ActionGroupOptions, ActionGroupOrientation, ActionGroupOverflowMode,
    ActionGroupSize,
};
use contixion_icons::IconName;
use contixion_input::{Key, Modifiers};
use contixion_layout::compute;

use super::action::Step;
use crate::action_button::{ActionButton, ActionButtonAction, ActionButtonState};
use crate::common::{Size, resolve_length_or};
use crate::menu::{MenuItemData, MenuState};
use crate::selection::{Selection, SelectionAction, SelectionMode};
use crate::tokens::{Scale, Theme, token_by_name};
use crate::view::{Measure, View};

/// 寸法を測る仮の親の一辺 (`Menu` の probe と同じ)。
const PROBE: f32 = 16_384.0;

/// `view` を仮の親へ置いて測った幅。測れなければ無限大 (収まらない扱い)。
fn probe_width(view: &View, measure: Measure<'_>) -> f32 {
    let Ok(built) = View::boxed()
        .size(PROBE, PROBE)
        .with(view.clone())
        .build(measure)
    else {
        return f32::INFINITY;
    };
    let layout = compute(&built.tree, [PROBE, PROBE]);
    layout.rects.get(2).map_or(f32::INFINITY, |rect| rect.width)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActionGroupState {
    pub options: ActionGroupOptions,
    pub items: Vec<ActionButtonState>,
    pub selection: Selection<usize>,
    pub focused_index: Option<usize>,
    /// overflow メニューが開いているか (`collapse` のときだけ意味を持つ)。
    pub is_menu_open: bool,
    /// `fit` が判定した、並べる項目数 (先頭から)。残りは overflow メニューに入る。
    /// `None` は未判定で、全項目とボタンを描く。
    pub visible_count: Option<usize>,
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
    /// `selects` を指定して作る。既定は `SelectionMode::None`。
    #[must_use]
    pub fn new(selects: SelectionMode) -> Self {
        let opts = ActionGroupOptions {
            enable_selection: !matches!(selects, SelectionMode::None),
            ..Default::default()
        };
        Self {
            options: opts,
            items: Vec::new(),
            selection: Selection::new(selects),
            focused_index: None,
            is_menu_open: false,
            visible_count: None,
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
        self.options.density = if compact {
            ActionGroupDensity::Compact
        } else {
            ActionGroupDensity::Regular
        };
        self
    }

    #[must_use]
    pub const fn with_justified(mut self, justified: bool) -> Self {
        self.options.is_justified = justified;
        self
    }

    #[must_use]
    pub const fn with_vertical(mut self, vertical: bool) -> Self {
        self.options.orientation = if vertical {
            ActionGroupOrientation::Vertical
        } else {
            ActionGroupOrientation::Horizontal
        };
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.options.is_emphasized = emphasized;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ActionGroupSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_overflow_mode(mut self, mode: ActionGroupOverflowMode) -> Self {
        self.options.overflow_mode = mode;
        self
    }

    /// `overflowMode` が `collapse` か。
    #[must_use]
    pub const fn is_overflow_collapse(&self) -> bool {
        matches!(
            self.options.overflow_mode,
            ActionGroupOverflowMode::Collapse
        )
    }

    /// overflow ボタンの `aria-expanded` に対応する開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.is_menu_open
    }

    /// overflow ボタンの `aria-haspopup`。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "menu"
    }

    /// overflow ボタンの役割。
    #[must_use]
    pub const fn overflow_button_role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub const fn overflow_aria(&self) -> crate::view::Aria {
        crate::view::Aria::new(Role::Button)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Menu)
    }

    #[must_use]
    pub fn overflow_accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.overflow_aria().accesskit_node(popup)
    }

    /// 並べる項目数。未判定なら全部。
    pub(super) fn shown_count(&self) -> usize {
        if self.is_overflow_collapse() && !self.is_vertical() {
            self.visible_count
                .unwrap_or(self.items.len())
                .min(self.items.len())
        } else {
            self.items.len()
        }
    }

    /// overflow ボタンを描くか。判定済みで全部収まるときは描かない。
    pub(super) fn shows_overflow_button(&self) -> bool {
        self.is_overflow_collapse()
            && (self.is_vertical()
                || self.visible_count.is_none()
                || self.shown_count() < self.items.len())
    }

    /// overflow メニュー (SDD の `menu` 合成)。畳まれた項目だけを入れ、選択と無効を写す。
    /// 未判定のときは全項目。
    #[must_use]
    pub fn overflow_menu(&self) -> MenuState {
        // 未判定 (`None`) は全項目。判定済みは畳まれた分だけ。
        let shown = if self.is_overflow_collapse() && !self.is_vertical() {
            self.visible_count.unwrap_or(0).min(self.items.len())
        } else {
            0
        };
        let mut menu = MenuState::new();
        menu.items = self
            .items
            .iter()
            .enumerate()
            .skip(shown)
            .map(|(index, item)| {
                let mut entry = MenuItemData::new(item.label.clone().unwrap_or_default());
                entry.disabled = item.is_disabled || self.is_disabled;
                entry.selected = self.selection.contains(&index);
                entry
            })
            .collect();
        menu.selected_index = self
            .selection
            .selected()
            .iter()
            .find(|&&index| index >= shown)
            .map(|&index| index - shown);
        menu
    }

    /// グループの見た目を写した項目のボタン。
    pub(super) fn item_button(&self, index: usize) -> ActionButtonState {
        let mut button = self.items[index].clone();
        button.options.size = Size::from(self.options.size).into();
        button.options.is_quiet = self.is_quiet;
        button.options.is_emphasized = self.is_emphasized;
        button.options.is_selected = self.selection.contains(&index);
        button.focused = self.focused_index == Some(index);
        button.options.is_disabled |= self.is_disabled;
        button
    }

    pub(super) fn overflow_button(&self) -> ActionButtonState {
        let mut button = ActionButtonState::new().with_icon(IconName::More);
        button.options.size = Size::from(self.options.size).into();
        button.options.is_quiet = self.is_quiet;
        button.options.is_emphasized = self.is_emphasized;
        button.options.is_selected = self.is_menu_open;
        button.options.is_disabled = self.is_disabled;
        button
    }

    /// 利用可能幅 `available_width` に収まる項目数を測って `visible_count` へ記録する。
    /// 全部収まらなければ overflow ボタンの幅を確保し、先頭から収まる分だけ並べる。
    /// `collapse` でないときと `vertical` のときは判定を消す。幅が非数なら 0 として扱う。
    pub fn fit(&mut self, scale: Scale, measure: Measure<'_>, available_width: f32) {
        if !self.is_overflow_collapse() || self.is_vertical() {
            self.visible_count = None;
            return;
        }
        let available = if available_width.is_nan() {
            0.0
        } else {
            available_width.max(0.0)
        };
        let gap = self.gap(scale);
        let widths: Vec<f32> = (0..self.items.len())
            .map(|index| probe_width(&self.item_button(index).view(Theme::Light, scale), measure))
            .collect();
        let total = widths.iter().sum::<f32>()
            + gap * crate::num::usize_f32(widths.len().saturating_sub(1));
        if total <= available {
            self.visible_count = Some(self.items.len());
            self.is_menu_open = false;
            return;
        }
        let button = probe_width(&self.overflow_button().view(Theme::Light, scale), measure);
        let mut used = button;
        let mut shown = 0;
        for width in widths {
            let next = used + gap + width;
            if next > available {
                break;
            }
            used = next;
            shown += 1;
        }
        self.visible_count = Some(shown);
    }

    #[must_use]
    pub const fn is_compact(&self) -> bool {
        matches!(self.options.density, ActionGroupDensity::Compact)
    }

    #[must_use]
    pub const fn is_vertical(&self) -> bool {
        matches!(self.options.orientation, ActionGroupOrientation::Vertical)
    }

    #[must_use]
    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.contains(&index)
    }

    /// 項目間の間隔。`compact` は 0。それ以外は `s` が `spacing-75`、他が `spacing-100`。
    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        if self.is_compact() {
            return 0.0;
        }
        let (name, fallback) = match self.options.size {
            ActionGroupSize::S => ("spacing-75", 4.0),
            ActionGroupSize::M | ActionGroupSize::L | ActionGroupSize::Xl => ("spacing-100", 8.0),
        };
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    /// `selects` に応じたグループの役割。`single` は radiogroup、それ以外は toolbar。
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

    /// `selects` に応じた項目の役割。`single` は radio、`multiple` は checkbox、`none` は button。
    #[must_use]
    pub const fn item_role(&self) -> Role {
        match self.selection.mode() {
            SelectionMode::Single => Role::RadioButton,
            SelectionMode::Multiple => Role::CheckBox,
            SelectionMode::None => Role::Button,
        }
    }

    /// `compact` の項目の角丸 [左上, 右上, 右下, 左下]。先頭項目の始端側と末尾項目の終端側だけを丸める。
    pub(super) const fn joined_radii(&self, radius: f32, index: usize, last: usize) -> [f32; 4] {
        let lead = if index == 0 { radius } else { 0.0 };
        let trail = if index == last { radius } else { 0.0 };
        if self.is_vertical() {
            [lead, lead, trail, trail]
        } else {
            [lead, trail, trail, lead]
        }
    }

    fn is_enabled(&self, index: usize) -> bool {
        !self.is_disabled && self.items.get(index).is_some_and(|item| !item.is_disabled)
    }

    pub(super) fn enabled_indexes(&self) -> Vec<usize> {
        (0..self.items.len())
            .filter(|&index| self.is_enabled(index))
            .collect()
    }

    /// `focused_index` から `step` 方向の次の有効項目。端では止まる (SDD `traversal.wrap` は偽) ため、
    /// 先に有効項目が無ければ `None`。`focused_index` が `None` のとき、`Next` は先頭側、`Prev` は末尾側から探す。
    fn neighbor(&self, step: Step) -> Option<usize> {
        let order = self.enabled_indexes();
        let current = self
            .focused_index
            .and_then(|focused| order.iter().position(|&index| index == focused));
        let next = match (step, current) {
            (Step::Next, Some(position)) => position.checked_add(1),
            (Step::Next, None) => Some(0),
            (Step::Prev, Some(position)) => position.checked_sub(1),
            (Step::Prev, None) => order.len().checked_sub(1),
        }?;
        order.get(next).copied()
    }

    pub(super) fn select(&mut self, index: usize, modifiers: Modifiers) {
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

    pub(super) fn handle_key(&mut self, key: Key) {
        if key == Key::Escape {
            self.is_menu_open = false;
            return;
        }
        let (next, prev) = if self.is_vertical() {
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

    pub(super) fn forward(&mut self, index: usize, action: ActionButtonAction) {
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
            ActionButtonAction::SetHovered(_)
            | ActionButtonAction::SetActive(_)
            | ActionButtonAction::Tick(_) => {
                if let Some(item) = self.items.get_mut(index) {
                    let _ = ActionButton.reduce(item, action);
                }
            }
            ActionButtonAction::ToggleSelected | ActionButtonAction::Click => {}
        }
    }
}
