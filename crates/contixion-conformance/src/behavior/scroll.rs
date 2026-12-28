//! スクロールビューの挙動テスト。

use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    ScrollAxes, ScrollAxis, ScrollDir, ScrollView, ScrollViewAction, ScrollViewState,
};
use std::time::Duration;

/// `"a,b"` を 2 つの数にする。
fn pair(text: &str) -> Option<[f32; 2]> {
    let (a, b) = text.split_once(',')?;
    Some([a.trim().parse().ok()?, b.trim().parse().ok()?])
}

fn scroll_axis(text: &str) -> Option<ScrollAxis> {
    match text.trim() {
        "horizontal" => Some(ScrollAxis::Horizontal),
        "vertical" => Some(ScrollAxis::Vertical),
        _ => None,
    }
}

fn scroll_dir(text: &str) -> Option<ScrollDir> {
    match text.trim() {
        "backward" => Some(ScrollDir::Backward),
        "forward" => Some(ScrollDir::Forward),
        _ => None,
    }
}

/// `Name(args)` または `Name` を `ScrollViewAction` にする。書式は `cases/scroll-view.toml` の例を参照。
fn scroll_action(text: &str) -> Option<ScrollViewAction> {
    let (name, args) = match text.split_once('(') {
        Some((name, rest)) => (name, rest.strip_suffix(')')?),
        None => (text, ""),
    };
    let (head, tail) = args.split_once(',').unwrap_or((args, ""));
    match name {
        "Wheel" => {
            let [dx, dy] = pair(args)?;
            Some(ScrollViewAction::Wheel { dx, dy })
        }
        "ScrollTo" => Some(ScrollViewAction::ScrollTo(pair(args)?)),
        "ScrollIntoView" => {
            let (low, high) = args.split_once(';')?;
            let [x0, y0] = pair(low)?;
            let [x1, y1] = pair(high)?;
            Some(ScrollViewAction::ScrollIntoView {
                rect: [x0, y0, x1, y1],
            })
        }
        "Step" => Some(ScrollViewAction::Step {
            axis: scroll_axis(head)?,
            dir: scroll_dir(tail)?,
        }),
        "Page" => Some(ScrollViewAction::Page {
            axis: scroll_axis(head)?,
            dir: scroll_dir(tail)?,
        }),
        "ThumbPress" => Some(ScrollViewAction::ThumbPress {
            axis: scroll_axis(head)?,
            grab: tail.trim().parse().ok()?,
        }),
        "ThumbDrag" => Some(ScrollViewAction::ThumbDrag {
            axis: scroll_axis(head)?,
            pos: tail.trim().parse().ok()?,
        }),
        "ThumbRelease" => Some(ScrollViewAction::ThumbRelease),
        "Hover" => Some(ScrollViewAction::SetHovered(args.trim().parse().ok()?)),
        "Tick" => Some(ScrollViewAction::Tick(Duration::from_millis(
            args.trim().parse().ok()?,
        ))),
        _ => None,
    }
}

/// 初期値: `axes` (vertical | horizontal | both)、`viewport` と `content` (`"w,h"`)。
/// 操作列: `Wheel(dx,dy)`, `ScrollTo(x,y)`, `ScrollIntoView(x0,y0;x1,y1)`, `Step(axis,dir)`, `Page(axis,dir)`,
/// `ThumbPress(axis,grab)`, `ThumbDrag(axis,pos)`, `ThumbRelease`, `Hover(bool)`, `Tick(ms)` (決定的な経過時間)。
/// 期待値: `offset=x,y`, `target=x,y`, `animating=bool`, `dragging=bool`。
pub(super) fn behavior_scroll_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let axes = match b.initial.get("axes").map(String::as_str) {
        Some("horizontal") => ScrollAxes::Horizontal,
        Some("both") => ScrollAxes::Both,
        _ => ScrollAxes::Vertical,
    };
    let mut state = ScrollViewState::new(axes);
    let mut view = ScrollView;
    let measured = ScrollViewAction::Measured {
        viewport: b
            .initial
            .get("viewport")
            .and_then(|v| pair(v))
            .unwrap_or([0.0; 2]),
        content: b
            .initial
            .get("content")
            .and_then(|v| pair(v))
            .unwrap_or([0.0; 2]),
    };
    let _ = view.reduce(&mut state, measured);
    for text in &b.sequence {
        match scroll_action(text) {
            Some(action) => {
                let _ = view.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("offset", value)) => pair(value).is_some_and(|[x, y]| {
                (state.offset[0] - x).abs() < 1e-3 && (state.offset[1] - y).abs() < 1e-3
            }),
            Some(("target", value)) => pair(value).is_some_and(|[x, y]| {
                (state.target_offset[0] - x).abs() < 1e-3
                    && (state.target_offset[1] - y).abs() < 1e-3
            }),
            Some(("animating", value)) => value.trim().parse().ok() == Some(state.animating()),
            Some(("dragging", value)) => value.trim().parse().ok() == Some(state.is_dragging()),
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: offset={:?} target={:?} animating={} dragging={}",
                state.offset,
                state.target_offset,
                state.animating(),
                state.is_dragging()
            ));
        }
    }
}
