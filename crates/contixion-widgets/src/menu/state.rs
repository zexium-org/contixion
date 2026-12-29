use super::*;

/// SDD の `items` は生成されない。`items` が項目を保持する。
#[derive(Debug, Clone, PartialEq)]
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
    /// 根の面の存在遷移。開閉の概念はホストが持ち、`MenuAction::Open` / `Close` で伝える。
    /// 既定は開いた状態で静止し、単独描画 (`view` / `levels`) は従来どおり。
    pub(super) presence: Presence,
    pub(super) typeahead: String,
    pub(super) activated: Option<Vec<usize>>,
    /// 根の階層で `Dismiss` / `Escape` を受けた。ホストが閉じて `take_dismissed` で読み出す。
    pub(super) dismissed: bool,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            options: MenuOptions::default(),
            items: Vec::new(),
            selected_index: None,
            focused: None,
            hovered: None,
            active: None,
            disabled: false,
            open_submenu: Vec::new(),
            max_height: None,
            scroll: ScrollViewState::default(),
            presence: Presence::open(),
            typeahead: String::new(),
            activated: None,
            dismissed: false,
        }
    }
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
    pub(super) fn active_items(&self) -> &[MenuItemData] {
        items_at(&self.items, &self.open_submenu).unwrap_or_default()
    }

    /// 最も内側の開いた階層の、フォーカスできる項目の添字 (昇順)。
    pub(super) fn focusable(&self) -> Vec<usize> {
        self.active_items()
            .iter()
            .enumerate()
            .filter(|(_, item)| item.is_focusable())
            .map(|(index, _)| index)
            .collect()
    }

    /// `focused` の次 (`forward`) または前の有効な項目。端では止まる (SDD `traversal.wrap` は偽)。
    /// `focused` が無いときは、進行方向の端の項目。
    pub(super) fn step(&self, forward: bool) -> Option<usize> {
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

    pub(super) fn select(&mut self, index: usize) {
        if self.items.get(index).is_some_and(|item| !item.disabled) {
            self.selected_index = Some(index);
            for (i, item) in self.items.iter_mut().enumerate() {
                item.selected = i == index;
            }
        } else if self.items.is_empty() {
            self.selected_index = Some(index);
        }
    }

    pub(super) fn open_submenu_of(&mut self, index: usize) {
        self.open_submenu.push(index);
        self.focus_first();
    }

    /// 最も内側の階層の `index` を実行する。`Submenu` は開き、他は `activated` に記録する。
    pub(super) fn activate(&mut self, index: usize) {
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
    pub(super) fn choose(&mut self, path: &[usize]) {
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
    pub(super) fn dismiss(&mut self) {
        if self.at_root() {
            self.dismissed = true;
            self.focused = None;
            self.typeahead.clear();
        } else {
            self.close_submenu();
        }
    }

    pub(super) fn hover(&mut self, level: usize, index: usize) {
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

    pub(super) fn close_submenu(&mut self) {
        if let Some(index) = self.open_submenu.pop() {
            self.focused = Some(index);
        }
    }

    pub(super) fn activate_focused(&mut self) {
        if let Some(index) = self.focused {
            self.activate(index);
        }
    }

    pub(super) fn handle_key(&mut self, key: Key) -> Effect<MenuAction> {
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
            Key::PageUp | Key::PageDown | Key::Backspace | Key::Delete | Key::Tab | Key::F(_) => {}
        }
        Effect::none()
    }

    /// バッファへ `c` を足し、先頭が一致する項目へ移る。
    /// 1 文字のときは現在の項目の次から、複数文字のときは現在の項目から探す。
    pub(super) fn type_char(&mut self, c: char) -> Effect<MenuAction> {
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
    pub(super) fn row_span(&self, index: usize, scale: Scale) -> Option<[f32; 2]> {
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
