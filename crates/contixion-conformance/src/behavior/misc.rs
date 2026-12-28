//! その他部品の挙動テスト。

use super::helpers::*;
use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_widgets::{
    AlertBanner, AlertBannerAction, AlertBannerState, AlertDialog, AlertDialogAction,
    AlertDialogState, Coachmark, CoachmarkAction, CoachmarkState, ColorHandle, ColorHandleAction,
    ColorHandleState, ColorLoupe, ColorLoupeAction, ColorLoupeState, ContextualHelp,
    ContextualHelpAction, ContextualHelpState, InfieldButton, InfieldButtonAction,
    InfieldButtonState, Tags, TagsAction, TagsState, Thumbnail, ThumbnailAction, ThumbnailState,
};
use contixion_widgets_extras::{
    FieldGroup, FieldGroupAction, FieldGroupLayout, FieldGroupState, Modal, ModalAction, ModalKind,
    ModalState, Underlay, UnderlayAction, UnderlayState,
};

/// 操作列: `Open`, `Close`。期待値: `open=真偽`。
pub(super) fn behavior_alert_banner(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = AlertBannerState::new("Test");
    apply_all(
        b,
        failures,
        &mut AlertBanner,
        &mut state,
        |text| match text {
            "Open" => Some(AlertBannerAction::Open),
            "Close" => Some(AlertBannerAction::Close),
            _ => None,
        },
    );
    check_expected(b, failures, &[("open", state.is_open().to_string())]);
}

/// 初期値: `secondary`, `cancel` (真ならそのラベルを持つ)。操作列: `Open`, `Confirm`, `Secondary`, `Cancel`。
/// 期待値: `open=真偽`。
pub(super) fn behavior_alert_dialog(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = AlertDialogState::new("Test", "Test");
    if initial_flag(b, "secondary") {
        state = state.with_secondary("Secondary");
    }
    if initial_flag(b, "cancel") {
        state = state.with_cancel("Cancel");
    }
    apply_all(
        b,
        failures,
        &mut AlertDialog,
        &mut state,
        |text| match text {
            "Open" => Some(AlertDialogAction::Open),
            "Confirm" => Some(AlertDialogAction::Confirm),
            "Secondary" => Some(AlertDialogAction::Secondary),
            "Cancel" => Some(AlertDialogAction::Cancel),
            _ => None,
        },
    );
    check_expected(b, failures, &[("open", state.is_open().to_string())]);
}

/// 操作列: `Open`, `Close`。期待値: `open=真偽`。
pub(super) fn behavior_underlay(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = UnderlayState::new();
    apply_all(b, failures, &mut Underlay, &mut state, |text| match text {
        "Open" => Some(UnderlayAction::Open),
        "Close" => Some(UnderlayAction::Close),
        _ => None,
    });
    check_expected(b, failures, &[("open", state.is_open().to_string())]);
}

/// 初期値: `kind` (`default`, `fullscreen`, `takeover`)。操作列: `Open`, `Close`。
/// 期待値: `open=真偽`、`rect=x,y,幅,高さ` (画面 800x600、内容 400x200 の場合の内容の矩形)。
pub(super) fn behavior_modal(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let kind = match b.initial.get("kind").map(String::as_str) {
        Some("fullscreen") => ModalKind::Fullscreen,
        Some("takeover") => ModalKind::FullscreenTakeover,
        _ => ModalKind::Default,
    };
    let mut state = ModalState::new(kind);
    apply_all(b, failures, &mut Modal, &mut state, |text| match text {
        "Open" => Some(ModalAction::Open),
        "Close" => Some(ModalAction::Close),
        _ => None,
    });
    let rect = state
        .content_rect([800.0, 600.0], [400.0, 200.0])
        .map(|value| value.to_string())
        .join(",");
    check_expected(
        b,
        failures,
        &[("open", state.is_open().to_string()), ("rect", rect)],
    );
}

/// 操作列: `Toggle`, `Open`, `Close`, `SetDisabled(真偽)`。期待値: `open=真偽`, `disabled=真偽`。
pub(super) fn behavior_contextual_help(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ContextualHelpState::new("Test", "Test");
    apply_all(b, failures, &mut ContextualHelp, &mut state, |text| {
        let (name, args) = call(text)?;
        match name {
            "Toggle" => Some(ContextualHelpAction::Toggle),
            "Open" => Some(ContextualHelpAction::Open),
            "Close" => Some(ContextualHelpAction::Close),
            "SetDisabled" => Some(ContextualHelpAction::SetDisabled(flag_arg(args)?)),
            _ => None,
        }
    });
    check_expected(
        b,
        failures,
        &[
            ("open", state.is_open().to_string()),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

/// 操作列: `SetLayout(vertical|horizontal)`。期待値: `layout=vertical|horizontal`。
pub(super) fn behavior_field_group(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = FieldGroupState::new();
    apply_all(b, failures, &mut FieldGroup, &mut state, |text| {
        let (name, args) = call(text)?;
        match (name, args.trim()) {
            ("SetLayout", "vertical") => {
                Some(FieldGroupAction::SetLayout(FieldGroupLayout::Vertical))
            }
            ("SetLayout", "horizontal") => {
                Some(FieldGroupAction::SetLayout(FieldGroupLayout::Horizontal))
            }
            _ => None,
        }
    });
    let layout = match state.layout {
        FieldGroupLayout::Vertical => "vertical",
        FieldGroupLayout::Horizontal => "horizontal",
    };
    check_expected(b, failures, &[("layout", layout.to_string())]);
}

fn tags_action(text: &str) -> Option<TagsAction> {
    let (name, args) = call(text)?;
    match name {
        "Remove" => Some(TagsAction::Remove(args.trim().parse().ok()?)),
        "Add" => Some(TagsAction::Add(args.trim().to_owned())),
        "SetFocused" => Some(TagsAction::SetFocused(match args.trim() {
            "none" => None,
            index => Some(index.parse().ok()?),
        })),
        "FocusNext" => Some(TagsAction::FocusNext),
        "FocusPrevious" => Some(TagsAction::FocusPrevious),
        "DeleteFocused" => Some(TagsAction::DeleteFocused),
        "SetDisabled" => Some(TagsAction::SetDisabled(flag_arg(args)?)),
        _ => None,
    }
}

/// 初期値: `items` (`a,b,c`)、`fixed` (削除できない項目の添字 `1,2`)。
/// 操作列: `Remove(添字)`, `Add(ラベル)`, `SetFocused(添字|none)`, `FocusNext`, `FocusPrevious`,
/// `DeleteFocused`, `SetDisabled(真偽)`。期待値: `count`, `labels` (`,` 区切り), `focused` (`none` か添字), `disabled`。
/// `"r,g,b,a"` を RGBA にする。要素数が 4 でなければ `None`。
fn rgba_arg(args: &str) -> Option<[f32; 4]> {
    let mut parts = args.split(',').map(|part| part.trim().parse::<f32>().ok());
    let color = [
        parts.next()??,
        parts.next()??,
        parts.next()??,
        parts.next()??,
    ];
    parts.next().is_none().then_some(color)
}

fn rgba_text(color: [f32; 4]) -> String {
    color.map(|channel| channel.to_string()).join(",")
}

fn coachmark_action(text: &str) -> Option<CoachmarkAction> {
    match text {
        "Next" => Some(CoachmarkAction::Next),
        "Previous" => Some(CoachmarkAction::Previous),
        "Open" => Some(CoachmarkAction::Open),
        "Close" => Some(CoachmarkAction::Close),
        _ => None,
    }
}

pub(super) fn behavior_coachmark(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let total = b
        .initial
        .get("total")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(3);
    let mut state = CoachmarkState::new("Title", "Description", total);
    apply_all(b, failures, &mut Coachmark, &mut state, coachmark_action);
    check_expected(
        b,
        failures,
        &[
            ("step", state.step().to_string()),
            ("total", state.total().to_string()),
            ("open", state.is_open().to_string()),
            ("last", state.is_last().to_string()),
            ("page", state.page_text()),
        ],
    );
}

fn color_handle_action(text: &str) -> Option<ColorHandleAction> {
    let (name, args) = call(text)?;
    match name {
        "SetColor" => Some(ColorHandleAction::SetColor(rgba_arg(args)?)),
        "SetFocused" => Some(ColorHandleAction::SetFocused(flag_arg(args)?)),
        "SetDisabled" => Some(ColorHandleAction::SetDisabled(flag_arg(args)?)),
        _ => None,
    }
}

pub(super) fn behavior_color_handle(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ColorHandleState::new([0.0, 0.0, 0.0, 1.0]);
    apply_all(
        b,
        failures,
        &mut ColorHandle,
        &mut state,
        color_handle_action,
    );
    check_expected(
        b,
        failures,
        &[
            ("color", rgba_text(state.color)),
            ("focused", state.is_focused().to_string()),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

fn color_loupe_action(text: &str) -> Option<ColorLoupeAction> {
    let (name, args) = call(text)?;
    match name {
        "Open" => Some(ColorLoupeAction::Open),
        "Close" => Some(ColorLoupeAction::Close),
        "SetColor" => Some(ColorLoupeAction::SetColor(rgba_arg(args)?)),
        _ => None,
    }
}

pub(super) fn behavior_color_loupe(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ColorLoupeState::new([0.0, 0.0, 0.0, 1.0]);
    apply_all(b, failures, &mut ColorLoupe, &mut state, color_loupe_action);
    check_expected(
        b,
        failures,
        &[
            ("color", rgba_text(state.color)),
            ("open", state.is_open().to_string()),
        ],
    );
}

fn thumbnail_action(text: &str) -> Option<ThumbnailAction> {
    let (name, args) = call(text)?;
    match name {
        "SetDisabled" => Some(ThumbnailAction::SetDisabled(flag_arg(args)?)),
        "SetFill" => Some(ThumbnailAction::SetFill(rgba_arg(args)?)),
        _ => None,
    }
}

pub(super) fn behavior_thumbnail(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ThumbnailState::new("Cover", [0.0, 0.0, 0.0, 1.0]);
    apply_all(b, failures, &mut Thumbnail, &mut state, thumbnail_action);
    check_expected(
        b,
        failures,
        &[
            ("fill", rgba_text(state.fill)),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

pub(super) fn behavior_tags(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let fixed = b.initial.get("fixed").map_or_else(Vec::new, |v| indexes(v));
    let labels = b.initial.get("items").map_or("", String::as_str);
    let mut state = labels
        .split(',')
        .filter(|label| !label.is_empty())
        .enumerate()
        .fold(TagsState::new(), |state, (index, label)| {
            state.with_item(label, !fixed.contains(&index))
        });
    apply_all(b, failures, &mut Tags, &mut state, tags_action);
    let names = state
        .items
        .iter()
        .map(|item| item.label.as_str())
        .collect::<Vec<_>>()
        .join(",");
    check_expected(
        b,
        failures,
        &[
            ("count", state.items.len().to_string()),
            ("labels", names),
            (
                "focused",
                state
                    .focused()
                    .map_or_else(|| "none".to_owned(), |index| index.to_string()),
            ),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

/// 操作列: `SetHovered(真偽)`, `SetFocused(真偽)`, `SetActive(真偽)`, `SetDisabled(真偽)`, `Click`。
/// 期待値: `hovered`, `focused`, `active`, `disabled` の各 `=真偽`。
pub(super) fn behavior_infield_button(
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
    mut state: InfieldButtonState,
) {
    apply_all(b, failures, &mut InfieldButton, &mut state, |text| {
        let (name, args) = call(text)?;
        match name {
            "SetHovered" => Some(InfieldButtonAction::SetHovered(flag_arg(args)?)),
            "SetFocused" => Some(InfieldButtonAction::SetFocused(flag_arg(args)?)),
            "SetActive" => Some(InfieldButtonAction::SetActive(flag_arg(args)?)),
            "SetDisabled" => Some(InfieldButtonAction::SetDisabled(flag_arg(args)?)),
            "Click" => Some(InfieldButtonAction::Click),
            _ => None,
        }
    });
    check_expected(
        b,
        failures,
        &[
            ("hovered", state.hovered.to_string()),
            ("focused", state.focused.to_string()),
            ("active", state.active.to_string()),
            ("disabled", state.disabled.to_string()),
        ],
    );
}
