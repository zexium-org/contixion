use super::samples_a::label;
use crate::schema::AppearanceTest;
use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    ActionBarState, ActionButtonState, ActionGroupState, ButtonGroupState, ButtonState,
    CloseButtonState, ListView, ListViewAction, ListViewState, Modifiers, SelectionMode, Size,
    SwitchState, TabItem, Table, TableAction, TableState, TabsState, TextFieldState, ToastState,
    TooltipState, TrayState, TreeRowMeta, TreeView, TreeViewAction, TreeViewState, View, view,
};
use contixion_widgets::{
    AlertBannerState, AlertBannerVariant, AlertDialogState, AlertDialogVariant, CoachmarkState,
    ColorHandleState, ColorLoupeState, ContextualHelpState, ContextualHelpVariant,
    IllustratedMessageState, InfieldButtonKind, InfieldButtonState, TagsState, ThumbnailState,
};
use contixion_widgets_extras::{
    FieldGroupLayout, FieldGroupState, ModalKind, ModalState, UnderlayState,
};
use contixion_widgets_extras::{TopNavItem, TopNavState};

pub(super) fn sample_switch(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SwitchState::new("Switch");
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_table(theme: Theme, scale: Scale) -> View {
    let mut v = TableState::new(3);
    let _ = Table.reduce(&mut v, TableAction::SelectRow(1));
    let header = ["Name".to_string(), "Type".to_string()];
    let cells: Vec<Vec<String>> = (1..=3)
        .map(|r| vec![format!("Item {r}"), "Value".to_string()])
        .collect();
    v.view_with(theme, scale, 200.0, &header, &cells, |_| 0)
}

pub(super) fn sample_list_view(theme: Theme, scale: Scale) -> View {
    let mut v = ListViewState::new(3, SelectionMode::Single);
    let _ = ListView.reduce(
        &mut v,
        ListViewAction::Click {
            index: 1,
            modifiers: Modifiers::default(),
        },
    );
    v.view_with(
        theme,
        scale,
        [240.0, 200.0],
        |index| format!("Item {}", index + 1),
        |_| 0,
    )
}

pub(super) fn sample_tree_view(theme: Theme, scale: Scale) -> View {
    let mut v = TreeViewState::new(SelectionMode::Single);
    let row = |id, depth, expandable| TreeRowMeta {
        id,
        depth,
        expandable,
    };
    let rows = vec![row(1, 0, true), row(2, 1, true), row(3, 1, false)];
    let _ = TreeView.reduce(&mut v, TreeViewAction::SetRows(rows));
    let _ = TreeView.reduce(&mut v, TreeViewAction::Expand(1));
    let _ = TreeView.reduce(
        &mut v,
        TreeViewAction::Click {
            id: 2,
            modifiers: Modifiers::default(),
        },
    );
    v.view_with(
        theme,
        scale,
        [240.0, 200.0],
        |id| format!("Node {id}"),
        |_| 0,
    )
}

pub(super) fn sample_tabs(theme: Theme, scale: Scale) -> View {
    let mut v = TabsState::new();
    for name in ["Tab 1", "Tab 2", "Tab 3"] {
        v.items.push(TabItem {
            label: name.into(),
            disabled: false,
        });
    }
    v.selected_index = 0;
    v.view(theme, scale)
}

pub(super) fn sample_text_field(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = TextFieldState::new("");
    v.size = size.into();
    v.placeholder = "Placeholder".into();
    v.view(theme, scale)
}

pub(super) fn sample_toast(theme: Theme, scale: Scale) -> View {
    let mut v = ToastState::new("Toast message");
    v.open = true;
    v.view(theme, scale)
}

pub(super) fn sample_tooltip(theme: Theme, scale: Scale) -> View {
    let mut v = TooltipState::new("Tooltip");
    v.open = true;
    v.view(theme, scale)
}

pub(super) fn sample_top_nav(theme: Theme, scale: Scale) -> View {
    let mut v = TopNavState::new();
    for name in ["Home", "Docs", "Blog"] {
        v.items.push(TopNavItem {
            label: name.into(),
            href: None,
        });
    }
    v.selected_index = Some(0);
    v.view(theme, scale)
}

pub(super) fn sample_tray(theme: Theme, scale: Scale) -> View {
    let mut v = TrayState::new();
    v.open = true;
    v.view_with(theme, scale, vec![label("Tray content")])
}

pub(super) fn group_items(group: ActionGroupState) -> ActionGroupState {
    ["One", "Two", "Three"]
        .into_iter()
        .fold(group, |group, name| {
            group.with_item(ActionButtonState::new().with_label(name))
        })
}

pub(super) fn sample_action_group(
    app: &AppearanceTest,
    size: Size,
    theme: Theme,
    scale: Scale,
) -> View {
    let mut v = group_items(ActionGroupState::new(SelectionMode::Multiple).with_size(size))
        .with_compact(app.name.contains("compact"));
    v.selection
        .apply(contixion_widgets::SelectionAction::Toggle(1), &[0, 1, 2]);
    v.view(theme, scale)
}

pub(super) fn sample_toggle_button_group(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = group_items(ActionGroupState::toggle_button_group().with_size(size));
    v.selection
        .apply(contixion_widgets::SelectionAction::Toggle(0), &[0, 1, 2]);
    v.view(theme, scale)
}

pub(super) fn sample_action_button_group(size: Size, theme: Theme, scale: Scale) -> View {
    let v = group_items(ActionGroupState::action_button_group().with_size(size));
    v.view(theme, scale)
}

pub(super) fn sample_button_group(
    app: &AppearanceTest,
    size: Size,
    theme: Theme,
    scale: Scale,
) -> View {
    let mut v = ButtonGroupState::new().with_vertical(app.name.contains("vertical"));
    v.items = vec![ButtonState::new("One"), ButtonState::new("Two")];
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_close_button(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = CloseButtonState::new();
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_action_bar(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let mut actions = ActionGroupState::new(SelectionMode::None).with_quiet(true);
    actions.items = ["Edit", "Delete"]
        .into_iter()
        .map(|name| ActionButtonState::new().with_label(name))
        .collect();
    let mut v = ActionBarState::new();
    v.open = true;
    v.count = 2;
    v.is_emphasized = app.name.contains("emphasized");
    actions.options.is_emphasized = v.is_emphasized;
    v.view_with(theme, scale, actions.view(theme, scale))
}

pub(super) fn sample_alert_banner(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let variant = match app.variant.as_str() {
        "info" => AlertBannerVariant::Informative,
        "negative" => AlertBannerVariant::Negative,
        _ => AlertBannerVariant::Neutral,
    };
    AlertBannerState::new("Banner text")
        .with_variant(variant)
        .with_dismissible(app.treatment == "dismissible")
        .with_open(true)
        .view(theme, scale)
}

pub(super) fn sample_alert_dialog(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let variant = match app.variant.as_str() {
        "destructive" => AlertDialogVariant::Destructive,
        "warning" => AlertDialogVariant::Warning,
        _ => AlertDialogVariant::Confirmation,
    };
    AlertDialogState::new("Discard changes?", "Unsaved changes will be lost.")
        .with_variant(variant)
        .with_confirm("Discard")
        .with_cancel("Cancel")
        .view(theme, scale)
}

/// 覆いの下に「Page」の文字を置く。覆い単体では根が描画対象にならないため、親を設ける。
pub(super) fn sample_underlay(theme: Theme, scale: Scale) -> View {
    View::boxed().size(320.0, 200.0).with(label("Page")).with(
        UnderlayState::new()
            .with_open(true)
            .view(theme, scale, [320.0, 200.0]),
    )
}

/// `treatment` は `fullscreen`, `takeover`。それ以外は中央に置く。
pub(super) fn sample_modal(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let kind = match app.treatment.as_str() {
        "fullscreen" => ModalKind::Fullscreen,
        "takeover" => ModalKind::FullscreenTakeover,
        _ => ModalKind::Default,
    };
    let body = view::surface(theme, scale)
        .pad_all(16.0)
        .with(label("Modal content"));
    ModalState::new(kind).with_open(true).view_with(
        theme,
        scale,
        [480.0, 320.0],
        [240.0, 120.0],
        body,
    )
}

/// `treatment = "open"` で面を開く。`variant = "info"` は情報のアイコン。
pub(super) fn sample_contextual_help(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let variant = if app.variant == "info" {
        ContextualHelpVariant::Info
    } else {
        ContextualHelpVariant::Help
    };
    ContextualHelpState::new("Permission required", "Ask an admin for access.")
        .with_variant(variant)
        .with_open(app.treatment == "open")
        .view(theme, scale)
}

/// `treatment = "horizontal"` で横に並べる。
pub(super) fn sample_field_group(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let layout = if app.treatment == "horizontal" {
        FieldGroupLayout::Horizontal
    } else {
        FieldGroupLayout::Vertical
    };
    FieldGroupState::new()
        .with_layout(layout)
        .with_help_text("Choose one.")
        .view_with(theme, scale, vec![label("Option A"), label("Option B")])
}

/// 削除できる 2 項目と、削除できない 1 項目。
pub(super) fn sample_tags(size: Size, theme: Theme, scale: Scale) -> View {
    TagsState::new()
        .with_size(size)
        .with_item("Design", true)
        .with_item("Motion", true)
        .with_item("Audio", false)
        .view(theme, scale)
}

pub(super) fn sample_infield_button(
    kind: InfieldButtonKind,
    size: Size,
    theme: Theme,
    scale: Scale,
) -> View {
    let mut v = InfieldButtonState::new(kind);
    v.size = size;
    v.view(theme, scale)
}

pub(super) fn sample_coachmark(theme: Theme, scale: Scale) -> View {
    CoachmarkState::new("Title", "Description", 3).view(theme, scale)
}

pub(super) fn sample_color_handle(theme: Theme, scale: Scale) -> View {
    ColorHandleState::new([0.2, 0.4, 1.0, 1.0]).view(theme, scale)
}

pub(super) fn sample_color_loupe(theme: Theme, scale: Scale) -> View {
    ColorLoupeState::new([0.2, 0.4, 1.0, 1.0])
        .with_open(true)
        .view(theme, scale)
}

pub(super) fn sample_illustrated_message(theme: Theme, scale: Scale) -> View {
    IllustratedMessageState::new("No results", "Try another search.").view_with(
        theme,
        scale,
        View::boxed().size(96.0, 96.0),
    )
}

pub(super) fn sample_thumbnail(size: Size, theme: Theme, scale: Scale) -> View {
    ThumbnailState::new("Cover", [0.2, 0.4, 1.0, 1.0])
        .with_size(size)
        .view(theme, scale)
}
