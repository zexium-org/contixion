//! Menu ウィジェット (SDD 準拠) と、浮かせた Menu の階層描画。
//!
//! 項目: `Item`, `Divider`, `Section`, `Submenu` (`MenuItemKind`)。`Item` は `icon`, `shortcut`, `checked` を持てる。
//! `checked` が `Some` の項目は、実行のたびに値を反転する (`MenuItemCheckBox`)。
//!
//! 階層: `open_submenu` は開いているサブメニューの項目の経路 (外側から)。`focused` は最も内側の開いた階層の項目。
//! 項目の実行は `activated` に経路として記録する。ホストは `take_activated` で読み出す。
//!
//! キー (最も内側の階層に作用する):
//! - `ArrowDown`, `ArrowUp`: 有効な項目へ移る。端では止まる (SDD `traversal.wrap` は偽)。`Home`, `End`: 最初と最後の有効項目。
//! - `Enter`, `Space`: `focused` を実行する。`Submenu` は開く。選択は `selectionMode` に従う (下記)。
//! - `ArrowRight`: `focused` が `Submenu` なら開く。`ArrowLeft`: 最も内側のサブメニューを閉じる。根では何もしない。
//! - `Escape` と `Dismiss`: 最も内側のサブメニューを閉じる。根では `dismissed` を立て、保持する側へ閉じるよう伝える
//!   (SDD `dismiss` 遷移)。ホストは `take_dismissed` で読み出す。
//!
//! 選択 (SDD `choose`): `selectionMode` が `single` なら実行した項目だけを選択し、再実行でも解除しない
//! (`allowsEmpty` は偽)。`multiple` なら実行のたびに反転する (`allowsEmpty` は真)。`no selection` と未指定は
//! 選択を変えず、実行だけを記録する (`emitWhenNone` は `activate`)。`checked` の反転は方式によらず行う。
//! - 文字: タイプアヘッド。ラベルの先頭が一致する項目へ移る。バッファは最後の入力の 1,000 ms 後に消える。
//!
//! 長いメニュー: `max_height` を超える根の階層は `ScrollView` で包む (`levels` のみ)。ホストは `ScrollViewAction::measured`
//! の結果を `MenuAction::Scroll` で送る。キーで `focused` が動いたら `reveal_focused` を呼ぶ。サブメニューは包まない。

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, EffectId, Reducer};
use contixion_design_data::components::{MenuOptions, MenuSelectionMode};
use contixion_icons::IconName;
use contixion_input::Key;
use contixion_layout::compute;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::placement::place;
use crate::popover::PopoverPlacement;
use crate::scroll_view::{ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::SelectionMode;
use crate::view::{self, Measure, View};

/// 面の最小幅 (論理 px)。SDD にトークンがないため、platform 拡張トークン `menu-minimum-width` (D-S9) が出典。
const MIN_WIDTH: f32 = 180.0;
/// 項目の左右の余白。
const PAD_X: f32 = 12.0;
/// 面の上下の余白。
const PAD_Y: f32 = 4.0;
/// 項目内の要素の間隔。
const GAP: f32 = 8.0;
/// 寸法を測る仮の親の一辺。
const PROBE: f32 = 16_384.0;
const TYPEAHEAD_RESET: Duration = Duration::from_millis(1_000);

/// タイプアヘッドのバッファを消す Effect の識別子。
struct TypeaheadTimer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItemKind {
    Item,
    Divider,
    /// 見出し。文字列は見出しの文言。
    Section(String),
    Submenu,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemData {
    pub label: String,
    pub disabled: bool,
    pub selected: bool,
    pub kind: MenuItemKind,
    pub icon: Option<IconName>,
    pub shortcut: Option<String>,
    pub checked: Option<bool>,
    /// `Submenu` の項目。
    pub children: Vec<Self>,
}

impl MenuItemData {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            selected: false,
            kind: MenuItemKind::Item,
            icon: None,
            shortcut: None,
            checked: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn divider() -> Self {
        Self {
            kind: MenuItemKind::Divider,
            ..Self::new("")
        }
    }

    #[must_use]
    pub fn section(title: impl Into<String>) -> Self {
        Self {
            kind: MenuItemKind::Section(title.into()),
            ..Self::new("")
        }
    }

    #[must_use]
    pub fn submenu(label: impl Into<String>, children: Vec<Self>) -> Self {
        Self {
            kind: MenuItemKind::Submenu,
            children,
            ..Self::new(label)
        }
    }

    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    #[must_use]
    pub const fn with_checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// フォーカスと実行の対象になる項目。区切り、見出し、無効な項目は対象外。
    #[must_use]
    pub const fn is_focusable(&self) -> bool {
        matches!(self.kind, MenuItemKind::Item | MenuItemKind::Submenu) && !self.disabled
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        match self.kind {
            MenuItemKind::Item if self.checked.is_some() => Role::MenuItemCheckBox,
            MenuItemKind::Item | MenuItemKind::Submenu => Role::MenuItem,
            MenuItemKind::Divider => Role::Splitter,
            MenuItemKind::Section(_) => Role::Group,
        }
    }
}

/// `items` から `path` (項目の添字の列) をたどった先のサブメニューの項目。
fn items_at<'a>(items: &'a [MenuItemData], path: &[usize]) -> Option<&'a [MenuItemData]> {
    path.iter().try_fold(items, |level, &index| {
        level.get(index).map(|item| item.children.as_slice())
    })
}

/// `path` が指す項目。`path` は空でないこと。
fn item_mut<'a>(items: &'a mut [MenuItemData], path: &[usize]) -> Option<&'a mut MenuItemData> {
    let (&first, rest) = path.split_first()?;
    let item = items.get_mut(first)?;
    if rest.is_empty() {
        Some(item)
    } else {
        item_mut(&mut item.children, rest)
    }
}

/// `items` から `path` をたどった先のサブメニューの項目 (可変)。
fn items_at_mut<'a>(
    items: &'a mut [MenuItemData],
    path: &[usize],
) -> Option<&'a mut [MenuItemData]> {
    let Some((&first, rest)) = path.split_first() else {
        return Some(items);
    };
    items_at_mut(&mut items.get_mut(first)?.children, rest)
}

fn divider_height(scale: Scale) -> f32 {
    resolve_length_or(
        token_by_name("menu-item-section-divider-height"),
        Theme::Light,
        scale,
        12.0,
    )
}

fn border_width(scale: Scale) -> f32 {
    resolve_length_or(token_by_name("border-width-100"), Theme::Light, scale, 1.0)
}

/// SDD の `items` は生成されない。`items` が項目を保持する。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuState {
    pub options: MenuOptions,
    pub items: Vec<MenuItemData>,
    pub selected_index: Option<usize>,
    /// 最も内側の開いた階層で、キーまたはポインタが指す項目。
    pub focused: Option<usize>,
    /// ポインタが指す項目。
    pub hovered: Option<usize>,
    /// 押されている項目。
    pub active: Option<usize>,
    /// 真なら、すべての操作を止める (`SetDisabled` を除く)。
    pub disabled: bool,
    /// 開いているサブメニューの項目の経路 (外側から)。空なら根の階層だけが開いている。
    pub open_submenu: Vec<usize>,
    /// 根の階層の最大の高さ。超える場合は `levels` が `ScrollView` で包む。
    pub max_height: Option<f32>,
    /// 根の階層のスクロール。
    pub scroll: ScrollViewState,
    typeahead: String,
    activated: Option<Vec<usize>>,
    /// 根の階層で `Dismiss` / `Escape` を受けた。ホストが閉じて `take_dismissed` で読み出す。
    dismissed: bool,
}

impl Deref for MenuState {
    type Target = MenuOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for MenuState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl MenuState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        let size = Size::from(self.options.size);
        let token = size.pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
            TokenName::ComponentHeight300,
        ]);
        let fallback = match scale {
            Scale::Desktop => [24.0, 32.0, 40.0, 48.0],
            Scale::Mobile => [32.0, 40.0, 48.0, 56.0],
        };
        resolve_length_or(Some(token), Theme::Light, scale, size.pick(fallback))
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Menu
    }

    /// タイプアヘッドのバッファ (小文字)。
    #[must_use]
    pub fn typeahead(&self) -> &str {
        &self.typeahead
    }

    /// 最後に実行された項目の経路。
    #[must_use]
    pub fn activated(&self) -> Option<&[usize]> {
        self.activated.as_deref()
    }

    /// 最後に実行された項目の経路を取り出し、未実行へ戻す。
    pub const fn take_activated(&mut self) -> Option<Vec<usize>> {
        self.activated.take()
    }

    /// 選択方式を設定する。`SelectionMode::None` は SDD の `no selection`。
    #[must_use]
    pub const fn with_selection_mode(mut self, mode: SelectionMode) -> Self {
        self.options.selection_mode = Some(match mode {
            SelectionMode::None => MenuSelectionMode::NoSelection,
            SelectionMode::Single => MenuSelectionMode::Single,
            SelectionMode::Multiple => MenuSelectionMode::Multiple,
        });
        self
    }

    /// 実効の選択方式。未指定は SDD の facet により選択なし。
    #[must_use]
    pub const fn choose_mode(&self) -> SelectionMode {
        match self.options.selection_mode {
            Some(MenuSelectionMode::Single) => SelectionMode::Single,
            Some(MenuSelectionMode::Multiple) => SelectionMode::Multiple,
            Some(MenuSelectionMode::NoSelection) | None => SelectionMode::None,
        }
    }

    /// 空の選択を許すか。SDD の `allowsEmpty` facet により `multiple` のときだけ真。
    #[must_use]
    pub const fn allows_empty_selection(&self) -> bool {
        matches!(self.choose_mode(), SelectionMode::Multiple)
    }

    /// 選択方式に応じた項目の役割 (SDD `itemRole`)。区切りと見出しは項目自身の役割。
    #[must_use]
    pub const fn item_role(&self, item: &MenuItemData) -> Role {
        match item.kind {
            MenuItemKind::Item => match self.choose_mode() {
                SelectionMode::Single => Role::MenuItemRadio,
                SelectionMode::Multiple => Role::MenuItemCheckBox,
                SelectionMode::None => Role::MenuItem,
            },
            MenuItemKind::Submenu | MenuItemKind::Divider | MenuItemKind::Section(_) => item.role(),
        }
    }

    /// 面 (`Role::Menu`) の AccessKit ノード。
    #[must_use]
    pub fn accesskit_node(&self) -> AccessNode {
        view::Aria::new(Role::Menu).accesskit_node(None)
    }

    /// `level` 階層の `index` 番目の項目の注釈。`Submenu` は `aria-expanded`
    /// (その項目のサブメニューが開いているか) と `aria-haspopup="menu"` を持つ。
    /// 経路が開いている階層と合わない・範囲外なら `None`。
    #[must_use]
    pub fn item_aria(&self, level: usize, index: usize) -> Option<view::Aria> {
        let path = self.open_submenu.get(..level)?;
        let item = items_at(&self.items, path)?.get(index)?;
        let aria = view::Aria::new(self.item_role(item));
        Some(if item.kind == MenuItemKind::Submenu {
            aria.expanded(self.open_submenu.get(level) == Some(&index))
                .has_popup(HasPopup::Menu)
        } else {
            aria
        })
    }

    /// `level` 階層の `index` 番目の項目の AccessKit ノード。`popup` は開いている
    /// サブメニューの面の `NodeId` (`aria-controls`)。閉じているときは `None`。
    #[must_use]
    pub fn item_node(
        &self,
        level: usize,
        index: usize,
        popup: Option<AccessNodeId>,
    ) -> Option<AccessNode> {
        Some(self.item_aria(level, index)?.accesskit_node(popup))
    }

    /// 根の階層で閉じる要求を受けたか。
    #[must_use]
    pub const fn is_dismissed(&self) -> bool {
        self.dismissed
    }

    /// 閉じる要求を取り出し、未要求へ戻す。
    pub const fn take_dismissed(&mut self) -> bool {
        let dismissed = self.dismissed;
        self.dismissed = false;
        dismissed
    }

    /// `path` が指す項目。
    #[must_use]
    pub fn item(&self, path: &[usize]) -> Option<&MenuItemData> {
        let (&last, parent) = path.split_last()?;
        items_at(&self.items, parent)?.get(last)
    }

    /// 開く前の状態へ戻す。項目と `selected_index`、`max_height` は変えない。
    pub fn reset(&mut self) {
        self.focused = None;
        self.open_submenu.clear();
        self.typeahead.clear();
        self.activated = None;
        self.dismissed = false;
        self.scroll.offset = [0.0, 0.0];
    }

    /// 最も内側の開いた階層の、最初の有効な項目へフォーカスする。
    pub fn focus_first(&mut self) {
        self.focused = self.focusable().first().copied();
    }

    /// 最も内側の開いた階層の、最後の有効な項目へフォーカスする。
    pub fn focus_last(&mut self) {
        self.focused = self.focusable().last().copied();
    }

    /// 根の階層だけが開いている。
    #[must_use]
    pub const fn at_root(&self) -> bool {
        self.open_submenu.is_empty()
    }

    /// `focused` が指す項目が、開ける `Submenu`。
    #[must_use]
    pub fn focused_opens_submenu(&self) -> bool {
        self.focused
            .and_then(|index| self.active_items().get(index))
            .is_some_and(|item| item.is_focusable() && item.kind == MenuItemKind::Submenu)
    }

    /// 最も内側の開いた階層の項目。
    fn active_items(&self) -> &[MenuItemData] {
        items_at(&self.items, &self.open_submenu).unwrap_or_default()
    }

    /// 最も内側の開いた階層の、フォーカスできる項目の添字 (昇順)。
    fn focusable(&self) -> Vec<usize> {
        self.active_items()
            .iter()
            .enumerate()
            .filter(|(_, item)| item.is_focusable())
            .map(|(index, _)| index)
            .collect()
    }

    /// `focused` の次 (`forward`) または前の有効な項目。端では止まる (SDD `traversal.wrap` は偽)。
    /// `focused` が無いときは、進行方向の端の項目。
    fn step(&self, forward: bool) -> Option<usize> {
        let order = self.focusable();
        let current = self
            .focused
            .and_then(|focused| order.iter().position(|&index| index == focused));
        let next = match (forward, current) {
            (true, Some(position)) => position.saturating_add(1).min(order.len() - 1),
            (true, None) => 0,
            (false, Some(position)) => position.saturating_sub(1),
            (false, None) => order.len().saturating_sub(1),
        };
        order.get(next).copied()
    }

    fn select(&mut self, index: usize) {
        if self.items.get(index).is_some_and(|item| !item.disabled) {
            self.selected_index = Some(index);
            for (i, item) in self.items.iter_mut().enumerate() {
                item.selected = i == index;
            }
        } else if self.items.is_empty() {
            self.selected_index = Some(index);
        }
    }

    fn open_submenu_of(&mut self, index: usize) {
        self.open_submenu.push(index);
        self.focus_first();
    }

    /// 最も内側の階層の `index` を実行する。`Submenu` は開き、他は `activated` に記録する。
    fn activate(&mut self, index: usize) {
        let Some(is_submenu) = self
            .active_items()
            .get(index)
            .filter(|item| item.is_focusable())
            .map(|item| item.kind == MenuItemKind::Submenu)
        else {
            return;
        };
        self.focused = Some(index);
        if is_submenu {
            self.open_submenu_of(index);
            return;
        }
        let mut path = self.open_submenu.clone();
        path.push(index);
        let toggled = item_mut(&mut self.items, &path).and_then(|item| item.checked.as_mut());
        if let Some(checked) = toggled {
            *checked = !*checked;
        }
        self.choose(&path);
        self.activated = Some(path);
    }

    /// `path` の項目を選択方式に従って選ぶ。同じ階層の兄弟だけを対象にする。
    /// `selected_index` は根の階層の選択を指す (複数選択では最初の選択項目、無ければ `None`)。
    fn choose(&mut self, path: &[usize]) {
        let mode = self.choose_mode();
        if mode == SelectionMode::None {
            return;
        }
        let Some((&index, parent)) = path.split_last() else {
            return;
        };
        if let Some(siblings) = items_at_mut(&mut self.items, parent) {
            for (i, item) in siblings.iter_mut().enumerate() {
                match mode {
                    // 空を許さないため、選択済みの再実行でも解除しない。
                    SelectionMode::Single => item.selected = i == index,
                    SelectionMode::Multiple if i == index => item.selected = !item.selected,
                    SelectionMode::Multiple | SelectionMode::None => {}
                }
            }
        }
        self.selected_index = self.items.iter().position(|item| item.selected);
    }

    /// 閉じる要求。サブメニューが開いていれば最も内側を閉じ、根では `dismissed` を立てる。
    fn dismiss(&mut self) {
        if self.at_root() {
            self.dismissed = true;
            self.focused = None;
            self.typeahead.clear();
        } else {
            self.close_submenu();
        }
    }

    fn hover(&mut self, level: usize, index: usize) {
        if self
            .open_submenu
            .get(level)
            .is_some_and(|&open| open != index)
        {
            self.open_submenu.truncate(level);
        }
        let focusable = self
            .active_items()
            .get(index)
            .is_some_and(MenuItemData::is_focusable);
        if level == self.open_submenu.len() && focusable {
            self.focused = Some(index);
        }
    }

    fn close_submenu(&mut self) {
        if let Some(index) = self.open_submenu.pop() {
            self.focused = Some(index);
        }
    }

    fn activate_focused(&mut self) {
        if let Some(index) = self.focused {
            self.activate(index);
        }
    }

    fn handle_key(&mut self, key: Key) -> Effect<MenuAction> {
        if !matches!(key, Key::Character(_)) {
            self.typeahead.clear();
        }
        match key {
            Key::ArrowDown => self.focused = self.step(true),
            Key::ArrowUp => self.focused = self.step(false),
            Key::Home => self.focus_first(),
            Key::End => self.focus_last(),
            Key::Enter => self.activate_focused(),
            Key::ArrowRight => {
                if let Some(index) = self.focused.filter(|_| self.focused_opens_submenu()) {
                    self.open_submenu_of(index);
                }
            }
            Key::ArrowLeft => self.close_submenu(),
            Key::Escape => self.dismiss(),
            Key::Character(' ') if self.typeahead.is_empty() => self.activate_focused(),
            Key::Character(c) => return self.type_char(c),
            Key::PageUp | Key::PageDown | Key::Backspace | Key::Delete | Key::Tab => {}
        }
        Effect::none()
    }

    /// バッファへ `c` を足し、先頭が一致する項目へ移る。
    /// 1 文字のときは現在の項目の次から、複数文字のときは現在の項目から探す。
    fn type_char(&mut self, c: char) -> Effect<MenuAction> {
        self.typeahead.extend(c.to_lowercase());
        let order = self.focusable();
        let current = self
            .focused
            .and_then(|focused| order.iter().position(|&index| index == focused));
        let begin = match current {
            Some(position) if self.typeahead.chars().count() == 1 => position + 1,
            Some(position) => position,
            None => 0,
        };
        let found = (0..order.len())
            .filter_map(|offset| order.get((begin + offset) % order.len()).copied())
            .find(|&index| {
                self.active_items()
                    .get(index)
                    .is_some_and(|item| item.label.to_lowercase().starts_with(&self.typeahead))
            });
        if found.is_some() {
            self.focused = found;
        }
        Effect::run(async { MenuAction::ClearTypeahead })
            .debounce(EffectId::of::<TypeaheadTimer>(), TYPEAHEAD_RESET)
    }

    /// 根の階層の `index` 行の [上端, 高さ] (内容座標)。
    fn row_span(&self, index: usize, scale: Scale) -> Option<[f32; 2]> {
        let (item_height, divider) = (self.item_height(scale), divider_height(scale));
        let height_of = |item: &MenuItemData| match item.kind {
            MenuItemKind::Divider => divider,
            _ => item_height,
        };
        let item = self.items.get(index)?;
        let above: f32 = self.items.iter().take(index).map(height_of).sum();
        Some([PAD_Y + above, height_of(item)])
    }

    /// 根の階層で `focused` が窓に入るよう、`scroll` を動かす。サブメニューが開いている間は何もしない。
    pub fn reveal_focused(&mut self, scale: Scale) {
        if !self.at_root() {
            return;
        }
        let Some([top, height]) = self.focused.and_then(|index| self.row_span(index, scale)) else {
            return;
        };
        let rect = [0.0, top, 0.0, top + height];
        let _ = ScrollView.reduce(&mut self.scroll, ScrollViewAction::ScrollIntoView { rect });
    }
}

/// `levels` が `View::target` に付ける部位。`tag` の値はホストが決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPart {
    /// `level` 階層 (根は 0) の `index` 番目の項目。
    Item { level: usize, index: usize },
    /// 根の階層の `ScrollView` の部位。
    Scroll(ScrollPart),
}

/// 浮かせた Menu の配置先。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuSite {
    /// 基準となる矩形 [x, y, 幅, 高さ]。
    pub anchor: [f32; 4],
    pub placement: PopoverPlacement,
    /// 基準から離す距離。
    pub offset: f32,
    /// 画面の [幅, 高さ]。
    pub viewport: [f32; 2],
}

/// 描画に使う寸法。
#[derive(Debug, Clone, Copy)]
struct Look {
    theme: Theme,
    scale: Scale,
    font: f32,
    item_height: f32,
    divider_height: f32,
}

impl Look {
    fn new(state: &MenuState, theme: Theme, scale: Scale) -> Self {
        Self {
            theme,
            scale,
            font: view::font(Size::M, scale),
            item_height: state.item_height(scale),
            divider_height: divider_height(scale),
        }
    }
}

fn row_view(look: Look, item: &MenuItemData, highlighted: bool, selected: bool) -> View {
    let Look {
        theme,
        scale,
        font,
        item_height,
        divider_height,
    } = look;
    let subdued = view::subdued_color(theme, scale);
    match &item.kind {
        MenuItemKind::Divider => View::row()
            .min_height(divider_height)
            .pad_x(PAD_X)
            .align_center()
            .with(
                View::boxed()
                    .height(1.0)
                    .grow(1.0)
                    .fill(view::gray(300, theme, scale)),
            ),
        MenuItemKind::Section(title) => View::row()
            .min_height(item_height)
            .pad_x(PAD_X)
            .align_center()
            .with(View::text(title.clone(), font, 700.0, subdued).grow(1.0)),
        MenuItemKind::Item | MenuItemKind::Submenu => {
            let color = view::content_color(theme, scale, item.disabled);
            let accent = view::accent_color(theme, scale);
            let icon = font * 1.2;
            let mut row = View::row()
                .min_height(item_height)
                .pad_x(PAD_X)
                .gap(GAP)
                .align_center();
            if highlighted && !item.disabled {
                let hover = view::token_color("menu-item-background-color-hover", theme, scale);
                row = row.fill(hover);
            }
            if let Some(name) = item.icon {
                row = row.with(View::icon(name, icon, color));
            }
            row = row.with(View::text(item.label.clone(), font, 400.0, color).grow(1.0));
            if let Some(shortcut) = &item.shortcut {
                row = row.with(View::text(shortcut.clone(), font, 400.0, subdued));
            }
            match (&item.kind, item.checked) {
                (MenuItemKind::Submenu, _) => {
                    row.with(View::icon(IconName::ChevronRight, icon, color))
                }
                (_, Some(true)) => row.with(View::icon(IconName::Checkmark, icon, accent)),
                (_, Some(false)) => row.with(View::boxed().size(icon, icon)),
                (_, None) if item.selected || selected => {
                    row.with(View::icon(IconName::Checkmark, icon, accent))
                }
                _ => row,
            }
        }
    }
}

/// 仮の親へ置いて測った、面の寸法と、指定した項目の矩形。
struct Probe {
    size: [f32; 2],
    row: Option<[f32; 4]>,
}

fn probe(view: &View, measure: Measure<'_>, row_tag: Option<u32>) -> Option<Probe> {
    let built = View::boxed()
        .size(PROBE, PROBE)
        .with(view.clone())
        .build(measure)
        .ok()?;
    let layout = compute(&built.tree, [PROBE, PROBE]);
    let surface = layout.rects.get(2)?;
    let row = row_tag.and_then(|wanted| {
        let target = built.targets.iter().find(|target| target.tag == wanted)?;
        let rect = layout.rects.get(built.tree.index(target.node))?;
        Some([rect.x, rect.y, rect.width, rect.height])
    });
    Some(Probe {
        size: [surface.width, surface.height],
        row,
    })
}

impl MenuState {
    /// `level` 階層の面。`window` が `Some` なら、内容を [幅, 高さ] の窓へ入れてスクロールできるようにする。
    fn level_view(
        &self,
        look: Look,
        level: usize,
        tag: Option<&dyn Fn(MenuPart) -> u32>,
        window: Option<[f32; 2]>,
    ) -> View {
        let path = self.open_submenu.get(..level).unwrap_or_default();
        let items = items_at(&self.items, path).unwrap_or_default();
        let highlighted = match self.open_submenu.get(level) {
            Some(&open) => Some(open),
            None => self.focused,
        };
        let rows = items.iter().enumerate().map(|(index, item)| {
            let selected = level == 0 && self.selected_index == Some(index);
            let row = row_view(look, item, highlighted == Some(index), selected);
            let row = match self.item_aria(level, index) {
                Some(aria) => row.aria(aria),
                None => row,
            };
            match tag {
                Some(tag) => row.target(tag(MenuPart::Item { level, index })),
                None => row,
            }
        });
        let surface = view::surface(look.theme, look.scale)
            .aria(view::Aria::new(Role::Menu))
            .min_size(MIN_WIDTH, 8.0)
            .stretch();
        match window {
            None => surface.pad_y(PAD_Y).with_all(rows),
            Some([width, height]) => {
                let content = View::column()
                    .stretch()
                    .pad_y(PAD_Y)
                    .min_width(width)
                    .with_all(rows);
                let scroll_tag = |part| tag.map_or(0, |tag| tag(MenuPart::Scroll(part)));
                surface.with(self.scroll.view_with(
                    look.theme,
                    look.scale,
                    [width, height],
                    content,
                    scroll_tag,
                ))
            }
        }
    }

    /// 根の階層の面。サブメニューと `max_height` は反映しない。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.level_view(Look::new(self, theme, scale), 0, None, None)
    }

    /// 開いている全階層の面。背面から前面の順で、各 `View` は `at` で画面座標へ置いてある。
    /// ホストが画面根の `Box` へ順に子として加える (D2)。
    ///
    /// 根は `site` へ `place` で置く。サブメニューは、開いている項目の右へ置き、画面端で左へ反転する。
    /// `tag` は項目と `ScrollView` の部位を `View::target` の `tag` へ変換する。
    #[must_use]
    pub fn levels(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        site: MenuSite,
        tag: impl Fn(MenuPart) -> u32,
    ) -> Vec<View> {
        let look = Look::new(self, theme, scale);
        let border = border_width(scale);
        let mut views = Vec::with_capacity(self.open_submenu.len() + 1);
        let mut parent = site.anchor;
        for level in 0..=self.open_submenu.len() {
            let row_tag = self
                .open_submenu
                .get(level)
                .map(|&index| tag(MenuPart::Item { level, index }));
            let mut view = self.level_view(look, level, Some(&tag), None);
            let Some(mut probed) = probe(&view, measure, row_tag) else {
                break;
            };
            if level == 0
                && let Some(max) = self.max_height
                && probed.size[1] > max
            {
                let window = [
                    2.0f32.mul_add(-border, probed.size[0]),
                    2.0f32.mul_add(-border, max).max(0.0),
                ];
                view = self.level_view(look, level, Some(&tag), Some(window));
                let Some(scrolled) = probe(&view, measure, row_tag) else {
                    break;
                };
                probed = scrolled;
            }
            let (placement, offset) = if level == 0 {
                (site.placement, site.offset)
            } else {
                (PopoverPlacement::Right, 0.0)
            };
            let ([x, y], _) = place(parent, probed.size, site.viewport, placement, offset);
            if let Some([row_x, row_y, width, height]) = probed.row {
                parent = [x + row_x, y + row_y, width, height];
            }
            views.push(view.at(x, y));
        }
        views
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuAction {
    Select(usize),
    AddItem(String),
    Key(Key),
    /// `level` 階層の `index` 番目へポインタが入った。より外側の階層の別の項目なら、内側の階層を閉じる。
    Hover {
        level: usize,
        index: usize,
    },
    /// `level` 階層の `index` 番目を押した。内側の階層を閉じてから実行する。
    Activate {
        level: usize,
        index: usize,
    },
    ClearTypeahead,
    /// 閉じる要求 (SDD `dismiss`)。サブメニューが開いていれば最も内側を閉じ、根では `dismissed` を立てる。
    Dismiss,
    SetActive(Option<usize>),
    ClearHover,
    SetDisabled(bool),
    /// 根の階層のスクロール。
    Scroll(ScrollViewAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Menu;

impl Reducer for Menu {
    type State = MenuState;
    type Action = MenuAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, MenuAction::SetDisabled(_) | MenuAction::Dismiss) {
            return Effect::none();
        }
        match action {
            MenuAction::SetActive(index) => state.active = index,
            MenuAction::ClearHover => state.hovered = None,
            MenuAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                if disabled {
                    state.hovered = None;
                    state.active = None;
                    state.focused = None;
                }
            }
            MenuAction::Select(index) => state.select(index),
            MenuAction::AddItem(label) => state.items.push(MenuItemData::new(label)),
            MenuAction::Key(key) => return state.handle_key(key),
            MenuAction::Hover { level, index } => {
                state.hovered = Some(index);
                state.hover(level, index);
            }
            MenuAction::Activate { level, index } => {
                state.open_submenu.truncate(level);
                state.activate(index);
            }
            MenuAction::ClearTypeahead => state.typeahead.clear(),
            MenuAction::Dismiss => state.dismiss(),
            MenuAction::Scroll(action) => {
                return ScrollView
                    .reduce(&mut state.scroll, action)
                    .map(MenuAction::Scroll);
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `platform.tokens.json` の `legacyKey` が `menu-minimum-width` の項目の `value` (px)。
    fn platform_px(legacy_key: &str) -> Option<f32> {
        let text = include_str!("../../../platform/extensions/tokens/platform.tokens.json");
        let needle = format!("\"legacyKey\": \"{legacy_key}\"");
        let (_, rest) = text.split_once(&needle)?;
        let (_, after_val) = rest.split_once("\"value\": \"")?;
        let (val_str, _) = after_val.split_once('"')?;
        val_str.strip_suffix("px")?.parse().ok()
    }

    fn fixture(mode: SelectionMode) -> MenuState {
        let mut state = MenuState::new().with_selection_mode(mode);
        state.items = vec![
            MenuItemData::new("Cut"),
            MenuItemData::new("Copy"),
            MenuItemData::new("Paste").with_disabled(true),
        ];
        state
    }

    fn key(state: &mut MenuState, key: Key) {
        let _ = Menu.reduce(state, MenuAction::Key(key));
    }

    #[test]
    fn traversal_stops_at_both_ends() {
        let mut state = fixture(SelectionMode::None);
        key(&mut state, Key::End);
        assert_eq!(state.focused, Some(1));
        key(&mut state, Key::ArrowDown);
        assert_eq!(state.focused, Some(1));
        key(&mut state, Key::Home);
        key(&mut state, Key::ArrowUp);
        assert_eq!(state.focused, Some(0));
    }

    #[test]
    fn single_choose_replaces_and_never_empties() {
        let mut state = fixture(SelectionMode::Single);
        let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 0 });
        assert_eq!(state.selected_index, Some(0));
        let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 1 });
        assert_eq!(
            (
                state.selected_index,
                state.items[0].selected,
                state.items[1].selected
            ),
            (Some(1), false, true)
        );
        let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 1 });
        assert_eq!(state.selected_index, Some(1));
        assert!(!state.allows_empty_selection());
    }

    #[test]
    fn multiple_choose_toggles_and_allows_empty() {
        let mut state = fixture(SelectionMode::Multiple);
        for index in [0, 1, 0] {
            let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index });
        }
        assert_eq!(
            (state.items[0].selected, state.items[1].selected),
            (false, true)
        );
        let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 1 });
        assert_eq!(state.selected_index, None);
        assert!(state.allows_empty_selection());
    }

    #[test]
    fn no_selection_activate_only_records() {
        let mut state = MenuState::new();
        state.items = vec![MenuItemData::new("Cut")];
        assert_eq!(state.choose_mode(), SelectionMode::None);
        let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 0 });
        assert_eq!(state.activated(), Some([0].as_slice()));
        assert!(!state.items[0].selected);
        assert_eq!(state.selected_index, None);
    }

    #[test]
    fn dismiss_at_root_sets_flag_and_escape_closes_submenu_first() {
        let mut state = MenuState::new();
        state.items = vec![MenuItemData::submenu(
            "More",
            vec![MenuItemData::new("Alpha")],
        )];
        key(&mut state, Key::ArrowDown);
        key(&mut state, Key::ArrowRight);
        key(&mut state, Key::Escape);
        assert!(!state.is_dismissed());
        assert!(state.at_root());
        key(&mut state, Key::Escape);
        assert!(state.take_dismissed());
        assert!(!state.is_dismissed());
        let _ = Menu.reduce(&mut state, MenuAction::Dismiss);
        assert!(state.is_dismissed());
    }

    #[test]
    fn submenu_aria_wiring_reaches_view_and_accesskit_node() {
        let mut state = MenuState::new();
        state.items = vec![
            MenuItemData::new("Cut"),
            MenuItemData::submenu("More", vec![MenuItemData::new("Alpha")]),
        ];
        assert_eq!(state.accesskit_node().role(), Role::Menu);
        let closed = state.item_node(0, 1, None).expect("submenu item");
        assert_eq!(closed.role(), Role::MenuItem);
        assert_eq!(closed.is_expanded(), Some(false));
        assert_eq!(closed.has_popup(), Some(HasPopup::Menu));
        assert!(closed.controls().is_empty());
        // 通常項目は expanded / haspopup を持たない。
        let plain = state.item_node(0, 0, None).expect("plain item");
        assert_eq!(plain.is_expanded(), None);
        assert_eq!(plain.has_popup(), None);
        assert!(state.item_node(0, 2, None).is_none());

        let view = state.view(Theme::Light, Scale::Desktop);
        assert_eq!(view.aria.map(|a| a.role), Some(Role::Menu));
        assert_eq!(view.children[1].aria.and_then(|a| a.expanded), Some(false));

        key(&mut state, Key::ArrowDown);
        key(&mut state, Key::ArrowDown);
        key(&mut state, Key::ArrowRight);
        let popup = AccessNodeId(9);
        let open = state.item_node(0, 1, Some(popup)).expect("submenu item");
        assert_eq!(open.is_expanded(), Some(true));
        assert_eq!(open.controls(), [popup]);
        let view = state.view(Theme::Light, Scale::Desktop);
        assert_eq!(view.children[1].aria.and_then(|a| a.expanded), Some(true));
    }

    #[test]
    fn min_width_equals_the_platform_token() {
        assert_eq!(platform_px("menu-minimum-width"), Some(MIN_WIDTH));
    }
}
