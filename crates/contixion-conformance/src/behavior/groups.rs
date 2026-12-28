//! グループ・計器系部品の挙動テスト。

use super::helpers::*;
use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    ActionBar, ActionBarAction, ActionBarState, ActionButtonState, ActionGroup, ActionGroupState,
    ButtonGroup, ButtonGroupAction, ButtonGroupState, ButtonState, CloseButton, CloseButtonState,
    Dropzone, DropzoneAction, DropzoneState, Meter, MeterAction, MeterState, MeterVariant,
    RangeHandle, RangeSlider, RangeSliderAction, RangeSliderState, SelectionMode,
};
use contixion_widgets_extras::{LevelMeter, LevelMeterAction, LevelMeterState};

/// 初期値: `items` (個数), `disabled_items` (`"0,3"`), `selects` (none | single | multiple), `vertical`, `disabled`。
/// 操作列: `Select(i[,shift|ctrl])`, `SelectAll`, `Clear`, `Key(名前)`, `Item(i,SetHovered(bool))`。
/// 期待値: `selected=0,2`, `focused=i`, `hovered=i` (空は該当なし)。
pub(super) fn behavior_action_group(
    component: &str,
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = match component {
        "ToggleButtonGroup" => ActionGroupState::toggle_button_group(),
        "ActionButtonGroup" => ActionGroupState::action_button_group(),
        _ => ActionGroupState::new(SelectionMode::None),
    };
    match b.initial.get("selects").map(String::as_str) {
        Some("single") => state.selection.set_mode(SelectionMode::Single),
        Some("multiple") => state.selection.set_mode(SelectionMode::Multiple),
        Some("none") => state.selection.set_mode(SelectionMode::None),
        _ => {}
    }
    let disabled = disabled_items(b);
    state.items = (0..item_count(b))
        .map(|index| {
            let mut item = ActionButtonState::new().with_label(format!("Item {index}"));
            item.options.is_disabled = disabled.contains(&index);
            item
        })
        .collect();
    state = state
        .with_vertical(initial_flag(b, "vertical"))
        .with_disabled(initial_flag(b, "disabled"));
    let mut group = ActionGroup;
    for text in &b.sequence {
        match action_group_action(text) {
            Some(action) => {
                let _ = group.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let selected = state
        .selection
        .selected()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let focused = index_text(state.focused_index);
    let hovered = index_text(state.items.iter().position(|item| item.hovered));
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("selected", value)) => value == selected,
            Some(("focused", value)) => value == focused,
            Some(("hovered", value)) => value == hovered,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: selected={selected} focused={focused} hovered={hovered}"
            ));
        }
    }
}

/// 初期値: `items`, `disabled_items`。操作列: `Item(i,SetHovered(bool))` 等。期待値: `hovered=i`, `active=i`。
pub(super) fn behavior_button_group(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let disabled = disabled_items(b);
    let mut state = ButtonGroupState::new();
    state.items = (0..item_count(b))
        .map(|index| {
            let mut item = ButtonState::new(format!("Item {index}"));
            item.options.is_disabled = disabled.contains(&index);
            item
        })
        .collect();
    let mut group = ButtonGroup;
    for text in &b.sequence {
        let parsed = call(text)
            .filter(|(name, _)| *name == "Item")
            .and_then(|(_, args)| item_args(args))
            .and_then(|(index, rest)| Some((index, button_action(rest)?)));
        match parsed {
            Some((index, action)) => {
                let _ = group.reduce(&mut state, ButtonGroupAction::Item { index, action });
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let hovered = index_text(state.items.iter().position(|item| item.hovered));
    let active = index_text(state.items.iter().position(|item| item.active));
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("hovered", value)) => value == hovered,
            Some(("active", value)) => value == active,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: hovered={hovered} active={active}"
            ));
        }
    }
}

/// 初期値: `disabled`。操作列: `SetHovered(bool)`, `SetFocused(bool)`, `SetActive(bool)`, `Click`。
/// 期待値: `hovered=bool`, `focused=bool`, `active=bool`。
pub(super) fn behavior_close_button(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = CloseButtonState::new();
    state.options.is_disabled = initial_flag(b, "disabled");
    let mut button = CloseButton;
    for text in &b.sequence {
        match close_button_action(text) {
            Some(action) => {
                let _ = button.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("hovered", value)) => flag_arg(value) == Some(state.hovered),
            Some(("focused", value)) => flag_arg(value) == Some(state.focused),
            Some(("active", value)) => flag_arg(value) == Some(state.active),
            _ => false,
        };
        if !ok {
            fail(format!("期待値: {exp}, 実際: {state:?}"));
        }
    }
}

/// 初期値: `open`, `close_disabled`。操作列: `Open`, `Close`, `SetCount(n)`, `CloseButton(動作)`。
/// 期待値: `open=bool`, `count=n`, `counter=文字`, `close_hovered=bool`。
pub(super) fn behavior_action_bar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = ActionBarState::new();
    state.open = initial_flag(b, "open");
    state.close_button.is_disabled = initial_flag(b, "close_disabled");
    let mut bar = ActionBar;
    for text in &b.sequence {
        let action = call(text).and_then(|(name, args)| match name {
            "Open" => Some(ActionBarAction::Open),
            "Close" => Some(ActionBarAction::Close),
            "SetCount" => Some(ActionBarAction::SetCount(args.trim().parse().ok()?)),
            "CloseButton" => Some(ActionBarAction::CloseButton(close_button_action(args)?)),
            _ => None,
        });
        match action {
            Some(action) => {
                let _ = bar.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => flag_arg(value) == Some(state.open),
            Some(("count", value)) => value.trim().parse().ok() == Some(state.count),
            Some(("counter", value)) => value == state.counter_text(),
            Some(("close_hovered", value)) => flag_arg(value) == Some(state.close_button.hovered),
            _ => false,
        };
        if !ok {
            fail(format!("期待値: {exp}, 実際: {state:?}"));
        }
    }
}

fn range_handle(text: &str) -> Option<RangeHandle> {
    match text.trim() {
        "Start" => Some(RangeHandle::Start),
        "End" => Some(RangeHandle::End),
        _ => None,
    }
}

fn range_slider_action(text: &str) -> Option<RangeSliderAction> {
    let (name, args) = call(text)?;
    match name {
        "SetStart" => Some(RangeSliderAction::SetStart(args.trim().parse().ok()?)),
        "SetEnd" => Some(RangeSliderAction::SetEnd(args.trim().parse().ok()?)),
        "StepUp" => Some(RangeSliderAction::StepUp(range_handle(args)?)),
        "StepDown" => Some(RangeSliderAction::StepDown(range_handle(args)?)),
        "Press" => Some(RangeSliderAction::Press(range_handle(args)?)),
        "Release" => Some(RangeSliderAction::Release),
        _ => None,
    }
}

/// 初期値の数値。未指定または解釈できなければ `default`。
fn initial_number(b: &BehaviorTest, key: &str, default: f64) -> f64 {
    b.initial
        .get(key)
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// 初期値: `min`, `max`, `step`, `min_distance`, `start`, `end`, `disabled`。
/// 操作列: `SetStart(n)`, `SetEnd(n)`, `StepUp(つまみ)`, `StepDown(つまみ)`, `Press(つまみ)`, `Release`。
/// 期待値: `start=n`, `end=n`, `active=Start|End|` (空は押下なし)。
pub(super) fn behavior_range_slider(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let min = initial_number(b, "min", 0.0);
    let max = initial_number(b, "max", 100.0);
    let mut state = RangeSliderState::new("Test", min, max)
        .with_disabled(initial_flag(b, "disabled"))
        .with_step(initial_number(b, "step", 1.0))
        .with_min_distance(initial_number(b, "min_distance", 0.0))
        .with_values(
            initial_number(b, "start", min),
            initial_number(b, "end", max),
        );
    let mut slider = RangeSlider;
    for text in &b.sequence {
        match range_slider_action(text) {
            Some(action) => {
                let _ = slider.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let active = state
        .active
        .map_or_else(String::new, |handle| format!("{handle:?}"));
    let equals = |value: &str, actual: f64| {
        value
            .trim()
            .parse::<f64>()
            .is_ok_and(|expected| (expected - actual).abs() < 1e-9)
    };
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("start", value)) => equals(value, state.start()),
            Some(("end", value)) => equals(value, state.end()),
            Some(("active", value)) => value == active,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: start={} end={} active={active}",
                state.start(),
                state.end()
            ));
        }
    }
}

fn meter_variant(text: &str) -> Option<MeterVariant> {
    match text.trim() {
        "Informative" => Some(MeterVariant::Informative),
        "Positive" => Some(MeterVariant::Positive),
        "Notice" => Some(MeterVariant::Notice),
        "Negative" => Some(MeterVariant::Negative),
        _ => None,
    }
}

fn meter_action(text: &str) -> Option<MeterAction> {
    let (name, args) = call(text)?;
    match name {
        "SetProgress" => Some(MeterAction::SetProgress(args.trim().parse().ok()?)),
        "SetVariant" => Some(MeterAction::SetVariant(meter_variant(args)?)),
        _ => None,
    }
}

/// 操作列: `SetProgress(n)`, `SetVariant(変種名)`。期待値: `progress=n`, `variant=変種名`。
pub(super) fn behavior_meter(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = MeterState::new();
    let mut meter = Meter;
    for text in &b.sequence {
        match meter_action(text) {
            Some(action) => {
                let _ = meter.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("progress", value)) => value
                .trim()
                .parse::<f32>()
                .is_ok_and(|expected| (expected - state.progress()).abs() < 1e-4),
            Some(("variant", value)) => value.trim() == format!("{:?}", state.variant),
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: progress={} variant={:?}",
                state.progress(),
                state.variant
            ));
        }
    }
}

/// `"-20,-10"` を値の列にする。空文字列は空。解釈できない要素があれば `None`。
fn float_list(text: &str) -> Option<Vec<f32>> {
    text.split(',')
        .filter(|part| !part.trim().is_empty())
        .map(|part| part.trim().parse().ok())
        .collect()
}

/// `Update(levels;elapsed_ms)`。`levels` は `,` 区切りの dB。
fn level_meter_action(text: &str) -> Option<LevelMeterAction> {
    let (name, args) = call(text)?;
    if name != "Update" {
        return None;
    }
    let (levels, elapsed_ms) = args.split_once(';')?;
    Some(LevelMeterAction::Update {
        levels: float_list(levels)?,
        elapsed_ms: elapsed_ms.trim().parse().ok()?,
    })
}

/// 操作列: `Update(dB,dB,...;経過ms)`。期待値: `levels=dB,...`, `peaks=dB,...`。
pub(super) fn behavior_level_meter(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = LevelMeterState::new("Test");
    let mut meter = LevelMeter;
    for text in &b.sequence {
        match level_meter_action(text) {
            Some(action) => {
                let _ = meter.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let (levels, peaks): (Vec<f32>, Vec<f32>) = (state.levels().collect(), state.peaks().collect());
    let equals = |value: &str, actual: &[f32]| {
        float_list(value).is_some_and(|expected| {
            expected.len() == actual.len()
                && expected
                    .iter()
                    .zip(actual)
                    .all(|(want, got)| (want - got).abs() < 1e-4)
        })
    };
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("levels", value)) => equals(value, &levels),
            Some(("peaks", value)) => equals(value, &peaks),
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: levels={levels:?} peaks={peaks:?}"
            ));
        }
    }
}

fn dropzone_action(text: &str) -> Option<DropzoneAction> {
    let (name, args) = call(text)?;
    match name {
        "DragEnter" => Some(DropzoneAction::DragEnter(args.trim().parse().ok()?)),
        "DragLeave" => Some(DropzoneAction::DragLeave),
        "Drop" => Some(DropzoneAction::Drop(args.trim().parse().ok()?)),
        "SetFocused" => Some(DropzoneAction::SetFocused(flag_arg(args)?)),
        "SetDisabled" => Some(DropzoneAction::SetDisabled(flag_arg(args)?)),
        _ => None,
    }
}

/// 操作列: `DragEnter(種類)`, `DragLeave`, `Drop(種類)`, `SetFocused(真偽)`, `SetDisabled(真偽)`。
/// 期待値: `drag_over=真偽`, `disabled=真偽`, `focused=真偽`。種類 0 は OS のファイル。
pub(super) fn behavior_dropzone(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = DropzoneState::new("Test");
    let mut dropzone = Dropzone;
    for text in &b.sequence {
        match dropzone_action(text) {
            Some(action) => {
                let _ = dropzone.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let actual = match exp.split_once('=') {
            Some(("drag_over", _)) => Some(state.drag_over()),
            Some(("disabled", _)) => Some(state.is_disabled()),
            Some(("focused", _)) => Some(state.focused),
            _ => None,
        };
        let expected = exp
            .split_once('=')
            .and_then(|(_, value)| value.trim().parse::<bool>().ok());
        if actual.is_none() || actual != expected {
            fail(format!(
                "期待値: {exp}, 実際: drag_over={} disabled={} focused={}",
                state.drag_over(),
                state.is_disabled(),
                state.focused
            ));
        }
    }
}
