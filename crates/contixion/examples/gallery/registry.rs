//! コンポーネント名レジストリ: 公開 `*State` 全件とカテゴリ、ギャラリー掲載有無。
//! 網羅性は `tests.rs` がソース走査と突き合わせて保証する。全件掲載済みで、
//! 未掲載 TODO は 0 件。

/// ギャラリーのカテゴリ (8 分類)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Category {
    Actions,
    Inputs,
    Color,
    Navigation,
    Collections,
    Overlays,
    Status,
    Typography,
}

impl Category {
    pub(super) const ALL: [Self; 8] = [
        Self::Actions,
        Self::Inputs,
        Self::Color,
        Self::Navigation,
        Self::Collections,
        Self::Overlays,
        Self::Status,
        Self::Typography,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Inputs => "Inputs",
            Self::Color => "Color",
            Self::Navigation => "Navigation",
            Self::Collections => "Collections",
            Self::Overlays => "Overlays",
            Self::Status => "Status",
            Self::Typography => "Typography",
        }
    }

    /// 見出しのヒット対象スロット。アンカージャンプの実測に使う。
    pub(super) const fn heading_slot(self) -> super::Slot {
        match self {
            Self::Actions => super::Slot::HeadingActions,
            Self::Inputs => super::Slot::HeadingInputs,
            Self::Color => super::Slot::HeadingColor,
            Self::Navigation => super::Slot::HeadingNavigation,
            Self::Collections => super::Slot::HeadingCollections,
            Self::Overlays => super::Slot::HeadingOverlays,
            Self::Status => super::Slot::HeadingStatus,
            Self::Typography => super::Slot::HeadingTypography,
        }
    }
}

/// レジストリ 1 件。`shown` はギャラリーにカードがあるか。
pub(super) struct Entry {
    pub(super) name: &'static str,
    pub(super) category: Category,
    pub(super) shown: bool,
}

const fn entry(name: &'static str, category: Category, shown: bool) -> Entry {
    Entry {
        name,
        category,
        shown,
    }
}

/// 公開 `*State` 全 112 件。全件 `shown: true` (未掲載 TODO 0 件)。
pub(super) const REGISTRY: &[Entry] = &[
    entry("ActionBarState", Category::Actions, true),
    entry("ActionButtonState", Category::Actions, true),
    entry("ActionGroupState", Category::Actions, true),
    entry("ButtonState", Category::Actions, true),
    entry("ButtonGroupState", Category::Actions, true),
    entry("CloseButtonState", Category::Actions, true),
    entry("FloatingActionButtonState", Category::Actions, true),
    entry("InfieldButtonState", Category::Actions, true),
    entry("LinkState", Category::Actions, true),
    entry("CheckboxState", Category::Inputs, true),
    entry("CheckboxGroupState", Category::Inputs, true),
    entry("ComboboxState", Category::Inputs, true),
    entry("DateFieldState", Category::Inputs, true),
    entry("DatePickerState", Category::Inputs, true),
    entry("FieldState", Category::Inputs, true),
    entry("FieldGroupState", Category::Inputs, true),
    entry("FieldLabelState", Category::Inputs, true),
    entry("FormItemState", Category::Inputs, true),
    entry("HelpTextState", Category::Inputs, true),
    entry("NumberFieldState", Category::Inputs, true),
    entry("PickerState", Category::Inputs, true),
    entry("RadioState", Category::Inputs, true),
    entry("RadioGroupState", Category::Inputs, true),
    entry("RangeSliderState", Category::Inputs, true),
    entry("RatingState", Category::Inputs, true),
    entry("SearchState", Category::Inputs, true),
    entry("SegmentedControlState", Category::Inputs, true),
    entry("SelectBoxState", Category::Inputs, true),
    entry("SelectBoxGroupState", Category::Inputs, true),
    entry("SliderState", Category::Inputs, true),
    entry("SwitchState", Category::Inputs, true),
    entry("TagFieldState", Category::Inputs, true),
    entry("TextAreaState", Category::Inputs, true),
    entry("TextFieldState", Category::Inputs, true),
    entry("TextInputState", Category::Inputs, true),
    entry("TimeFieldState", Category::Inputs, true),
    entry("ColorAreaState", Category::Color, true),
    entry("ColorControlState", Category::Color, true),
    entry("ColorFieldState", Category::Color, true),
    entry("ColorHandleState", Category::Color, true),
    entry("ColorLoupeState", Category::Color, true),
    entry("ColorSliderState", Category::Color, true),
    entry("ColorWheelState", Category::Color, true),
    entry("OpacityCheckerboardState", Category::Color, true),
    entry("SwatchState", Category::Color, true),
    entry("SwatchGroupState", Category::Color, true),
    entry("AccordionState", Category::Navigation, true),
    entry("BarPanelState", Category::Navigation, true),
    entry("BottomNavigationAndroidState", Category::Navigation, true),
    entry("BreadcrumbsState", Category::Navigation, true),
    entry("DisclosureState", Category::Navigation, true),
    entry("DividerState", Category::Navigation, true),
    entry("ScrollBarState", Category::Navigation, true),
    entry("ScrollViewState", Category::Navigation, true),
    entry("ScrollZoomBarState", Category::Navigation, true),
    entry("SidenavState", Category::Navigation, true),
    entry("SplitViewState", Category::Navigation, true),
    entry("StackItemState", Category::Navigation, true),
    entry("StandardPanelState", Category::Navigation, true),
    entry("SteplistState", Category::Navigation, true),
    entry("TabsState", Category::Navigation, true),
    entry("TopNavState", Category::Navigation, true),
    entry("AssetState", Category::Collections, true),
    entry("CalendarState", Category::Collections, true),
    entry("CardState", Category::Collections, true),
    entry("CardHorizontalState", Category::Collections, true),
    entry("CollectionCardState", Category::Collections, true),
    entry("ListViewState", Category::Collections, true),
    entry("TableState", Category::Collections, true),
    entry("TagGroupState", Category::Collections, true),
    entry("TagsState", Category::Collections, true),
    entry("ThumbnailState", Category::Collections, true),
    entry("TreeViewState", Category::Collections, true),
    entry("UserCardState", Category::Collections, true),
    entry("ActionMenuState", Category::Overlays, true),
    entry("AlertBannerState", Category::Overlays, true),
    entry("AlertDialogState", Category::Overlays, true),
    entry("CoachIndicatorState", Category::Overlays, true),
    entry("CoachmarkState", Category::Overlays, true),
    entry("ContextMenuState", Category::Overlays, true),
    entry("ContextualHelpState", Category::Overlays, true),
    entry("DialogState", Category::Overlays, true),
    entry("DropzoneState", Category::Overlays, true),
    entry("IllustratedMessageState", Category::Overlays, true),
    entry("InlineAlertState", Category::Overlays, true),
    entry("MenuState", Category::Overlays, true),
    entry("MenuBarState", Category::Overlays, true),
    entry("ModalState", Category::Overlays, true),
    entry("OverlayState", Category::Overlays, true),
    entry("OverlayStackState", Category::Overlays, true),
    entry("PopoverState", Category::Overlays, true),
    entry("TakeoverDialogState", Category::Overlays, true),
    entry("ToastState", Category::Overlays, true),
    entry("TooltipState", Category::Overlays, true),
    entry("TrayState", Category::Overlays, true),
    entry("UnderlayState", Category::Overlays, true),
    entry("AvatarState", Category::Status, true),
    entry("AvatarGroupState", Category::Status, true),
    entry("BadgeState", Category::Status, true),
    entry("InFieldProgressCircleState", Category::Status, true),
    entry("LevelMeterState", Category::Status, true),
    entry("MeterState", Category::Status, true),
    entry("NotificationBadgeState", Category::Status, true),
    entry("ProgressBarState", Category::Status, true),
    entry("ProgressCircleState", Category::Status, true),
    entry("StatusLightState", Category::Status, true),
    entry("BodyState", Category::Typography, true),
    entry("CodeState", Category::Typography, true),
    entry("DetailState", Category::Typography, true),
    entry("HeadingState", Category::Typography, true),
    entry("IconState", Category::Typography, true),
    entry("TitleState", Category::Typography, true),
];

/// カテゴリの (掲載数, 全件数)。
pub(super) fn counts(category: Category) -> (usize, usize) {
    let total = REGISTRY.iter().filter(|e| e.category == category).count();
    let shown = REGISTRY
        .iter()
        .filter(|e| e.category == category && e.shown)
        .count();
    (shown, total)
}

/// カテゴリの未掲載名 (TODO)。
pub(super) fn todo_names(category: Category) -> Vec<&'static str> {
    REGISTRY
        .iter()
        .filter(|e| e.category == category && !e.shown)
        .map(|e| e.name)
        .collect()
}

/// 検索クエリに名前が部分一致するか (大小無視、空クエリは全件)。
pub(super) fn matches(name: &str, query: &str) -> bool {
    query.is_empty()
        || name
            .to_ascii_lowercase()
            .contains(&query.to_ascii_lowercase())
}

/// カード名 (スロット名) からカテゴリを引く。状態名と異なるカードは対応付けする。
pub(super) fn category_of_card(card: &str) -> Category {
    let state = match card {
        "SegmentedField" => "DateFieldState",
        "ToggleButtonGroup" | "ActionButtonGroup" => "ActionGroupState",
        "VirtualTable" => "TableState",
        other => {
            return REGISTRY
                .iter()
                .find(|e| e.name.strip_suffix("State") == Some(other))
                .map_or(Category::Typography, |e| e.category);
        }
    };
    REGISTRY
        .iter()
        .find(|e| e.name == state)
        .map_or(Category::Typography, |e| e.category)
}
