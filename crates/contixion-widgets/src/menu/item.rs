use super::*;

/// 面の最小幅 (論理 px)。SDD にトークンがないため、platform 拡張トークン `menu-minimum-width` (D-S9) が出典。
pub(super) const MIN_WIDTH: f32 = 180.0;
/// 項目の左右の余白。
pub(super) const PAD_X: f32 = 12.0;
/// 面の上下の余白。
pub(super) const PAD_Y: f32 = 4.0;
/// 項目内の要素の間隔。
pub(super) const GAP: f32 = 8.0;
/// 寸法を測る仮の親の一辺。
pub(super) const PROBE: f32 = 16_384.0;
pub(super) const TYPEAHEAD_RESET: Duration = Duration::from_millis(1_000);

/// タイプアヘッドのバッファを消す Effect の識別子。
pub(super) struct TypeaheadTimer;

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
pub(super) fn items_at<'a>(
    items: &'a [MenuItemData],
    path: &[usize],
) -> Option<&'a [MenuItemData]> {
    path.iter().try_fold(items, |level, &index| {
        level.get(index).map(|item| item.children.as_slice())
    })
}

/// `path` が指す項目。`path` は空でないこと。
pub(super) fn item_mut<'a>(
    items: &'a mut [MenuItemData],
    path: &[usize],
) -> Option<&'a mut MenuItemData> {
    let (&first, rest) = path.split_first()?;
    let item = items.get_mut(first)?;
    if rest.is_empty() {
        Some(item)
    } else {
        item_mut(&mut item.children, rest)
    }
}

/// `items` から `path` をたどった先のサブメニューの項目 (可変)。
pub(super) fn items_at_mut<'a>(
    items: &'a mut [MenuItemData],
    path: &[usize],
) -> Option<&'a mut [MenuItemData]> {
    let Some((&first, rest)) = path.split_first() else {
        return Some(items);
    };
    items_at_mut(&mut items.get_mut(first)?.children, rest)
}

pub(super) fn divider_height(scale: Scale) -> f32 {
    resolve_length_or(
        token_by_name("menu-item-section-divider-height"),
        Theme::Light,
        scale,
        12.0,
    )
}

pub(super) fn border_width(scale: Scale) -> f32 {
    resolve_length_or(token_by_name("border-width-100"), Theme::Light, scale, 1.0)
}
