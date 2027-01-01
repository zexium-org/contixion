use contixion_layout::{TreeError, compute};

use super::action::{ScrollView, ScrollViewAction};
use super::state::{ScrollAxes, ScrollDir, ScrollPart, ScrollViewState};
use crate::host::hit_test;
use crate::motion::MotionPreference;
use crate::scroll_bar::ScrollAxis;
use crate::tokens::{Scale, Theme};
use crate::view::TextRun;
use crate::view::View;
use accesskit::Role;
use contixion_core::Reducer;
use std::time::Duration;

const X: ScrollAxis = ScrollAxis::Horizontal;
const Y: ScrollAxis = ScrollAxis::Vertical;
const BIG: [f32; 2] = [400.0, 400.0];
const WINDOW: [f32; 2] = [100.0, 100.0];

/// (name, enabled axes, content size, actions, expected `offset`).
type Case = (
    &'static str,
    ScrollAxes,
    [f32; 2],
    Vec<ScrollViewAction>,
    [f32; 2],
);

fn close(left: f32, right: f32) -> bool {
    (left - right).abs() < 1e-4
}

fn run(axes: ScrollAxes, content: [f32; 2], actions: &[ScrollViewAction]) -> ScrollViewState {
    let mut state = ScrollViewState::new(axes);
    let mut reducer = ScrollView;
    let measured = ScrollViewAction::Measured {
        viewport: WINDOW,
        content,
    };
    for &action in std::iter::once(&measured).chain(actions) {
        let _ = reducer.reduce(&mut state, action);
    }
    state.tick(Duration::from_secs(2));
    state
}

fn wheel(dx: f32, dy: f32) -> ScrollViewAction {
    ScrollViewAction::Wheel { dx, dy }
}

fn reveal(rect: [f32; 4]) -> ScrollViewAction {
    ScrollViewAction::ScrollIntoView { rect }
}

fn page(axis: ScrollAxis, dir: ScrollDir) -> ScrollViewAction {
    ScrollViewAction::Page { axis, dir }
}

fn at_100() -> ScrollViewAction {
    ScrollViewAction::ScrollTo([100.0, 100.0])
}

fn bound_cases() -> Vec<Case> {
    use ScrollAxes::{Both, Horizontal, Vertical};
    vec![
        (
            "wheel down",
            Both,
            BIG,
            vec![wheel(0.0, -50.0)],
            [0.0, 50.0],
        ),
        (
            "wheel right",
            Both,
            BIG,
            vec![wheel(-30.0, 0.0)],
            [30.0, 0.0],
        ),
        (
            "lower bound",
            Both,
            BIG,
            vec![wheel(20.0, 20.0)],
            [0.0, 0.0],
        ),
        (
            "upper bound",
            Both,
            BIG,
            vec![ScrollViewAction::ScrollTo([1000.0, 1000.0])],
            [300.0, 300.0],
        ),
        (
            "vertical ignores dx",
            Vertical,
            BIG,
            vec![wheel(-30.0, -10.0)],
            [0.0, 10.0],
        ),
        (
            "horizontal ignores dy",
            Horizontal,
            BIG,
            vec![wheel(-30.0, -10.0)],
            [30.0, 0.0],
        ),
        (
            "content smaller than viewport",
            Vertical,
            [100.0, 50.0],
            vec![ScrollViewAction::ScrollTo([10.0, 10.0])],
            [0.0, 0.0],
        ),
        (
            "measured reclamps",
            Vertical,
            BIG,
            vec![
                ScrollViewAction::ScrollTo([0.0, 300.0]),
                ScrollViewAction::Measured {
                    viewport: WINDOW,
                    content: [400.0, 200.0],
                },
            ],
            [0.0, 100.0],
        ),
    ]
}

fn into_view_cases() -> Vec<Case> {
    use ScrollAxes::Both;
    vec![
        (
            "into view: left",
            Both,
            BIG,
            vec![at_100(), reveal([10.0, 120.0, 50.0, 140.0])],
            [10.0, 100.0],
        ),
        (
            "into view: right",
            Both,
            BIG,
            vec![at_100(), reveal([250.0, 120.0, 300.0, 140.0])],
            [200.0, 100.0],
        ),
        (
            "into view: up",
            Both,
            BIG,
            vec![at_100(), reveal([120.0, 10.0, 140.0, 50.0])],
            [100.0, 10.0],
        ),
        (
            "into view: down",
            Both,
            BIG,
            vec![at_100(), reveal([120.0, 250.0, 140.0, 300.0])],
            [100.0, 200.0],
        ),
        (
            "into view: already inside",
            Both,
            BIG,
            vec![at_100(), reveal([120.0, 120.0, 140.0, 140.0])],
            [100.0, 100.0],
        ),
        (
            "into view: larger than viewport aligns the start",
            Both,
            BIG,
            vec![at_100(), reveal([20.0, 20.0, 320.0, 320.0])],
            [20.0, 20.0],
        ),
    ]
}

fn move_cases() -> Vec<Case> {
    use ScrollAxes::Both;
    use ScrollDir::{Backward, Forward};
    vec![
        (
            "step",
            Both,
            BIG,
            vec![
                ScrollViewAction::Step {
                    axis: Y,
                    dir: Forward,
                },
                ScrollViewAction::Step {
                    axis: X,
                    dir: Backward,
                },
            ],
            [0.0, 40.0],
        ),
        (
            "page",
            Both,
            BIG,
            vec![
                page(Y, Forward),
                page(Y, Forward),
                page(Y, Backward),
                page(X, Forward),
            ],
            [100.0, 100.0],
        ),
        (
            "non-finite wheel",
            Both,
            BIG,
            vec![wheel(f32::NAN, f32::INFINITY)],
            [0.0, 0.0],
        ),
    ]
}

fn check(cases: Vec<Case>) {
    for (name, axes, content, actions, expected) in cases {
        let state = run(axes, content, &actions);
        assert!(
            close(state.offset[0], expected[0]) && close(state.offset[1], expected[1]),
            "{name}: {:?} != {expected:?}",
            state.offset
        );
    }
}

#[test]
fn bounds_and_axes() {
    check(bound_cases());
}

#[test]
fn into_view() {
    check(into_view_cases());
}

#[test]
fn step_page_and_non_finite() {
    check(move_cases());
}

#[test]
fn thumb_drag_maps_pointer_to_offset() {
    let press = |axis, grab| ScrollViewAction::ThumbPress { axis, grab };
    let drag = |axis, pos| ScrollViewAction::ThumbDrag { axis, pos };
    let cases = [
        (vec![press(Y, 5.0), drag(Y, 80.0)], 300.0),
        (vec![press(Y, 5.0), drag(Y, 45.0)], 160.0),
        (vec![press(Y, 5.0), drag(Y, -50.0)], 0.0),
        (vec![press(Y, 5.0), drag(X, 80.0)], 0.0),
        (vec![drag(Y, 80.0)], 0.0),
        (
            vec![
                press(Y, 5.0),
                drag(Y, 45.0),
                ScrollViewAction::ThumbRelease,
                drag(Y, 80.0),
            ],
            160.0,
        ),
    ];
    for (actions, expected) in cases {
        let state = run(ScrollAxes::Vertical, BIG, &actions);
        assert!(
            close(state.offset[1], expected),
            "{actions:?}: {}",
            state.offset[1]
        );
        assert!(close(state.offset[0], 0.0));
    }
}

#[test]
fn thumb_press_requires_an_enabled_axis_and_release_clears_it() {
    let press = |axis| ScrollViewAction::ThumbPress { axis, grab: 0.0 };
    assert!(!run(ScrollAxes::Vertical, BIG, &[press(X)]).is_dragging());
    assert!(run(ScrollAxes::Vertical, BIG, &[press(Y)]).is_dragging());
    let released = [press(Y), ScrollViewAction::ThumbRelease];
    assert!(!run(ScrollAxes::Vertical, BIG, &released).is_dragging());
}

#[test]
fn track_excludes_the_corner_when_both_bars_show() {
    let press = ScrollViewAction::ThumbPress { axis: Y, grab: 0.0 };
    let drag = ScrollViewAction::ThumbDrag { axis: Y, pos: 64.0 };
    let state = run(ScrollAxes::Both, BIG, &[press, drag]);
    assert!(close(state.offset[1], 300.0));
}

#[test]
fn hover_is_recorded() {
    assert!(run(ScrollAxes::Both, BIG, &[ScrollViewAction::SetHovered(true)]).hovered);
}

fn tag(part: ScrollPart) -> u32 {
    match part {
        ScrollPart::Viewport => 0,
        ScrollPart::Content => 1,
        ScrollPart::Track(ScrollAxis::Vertical) => 2,
        ScrollPart::Thumb(ScrollAxis::Vertical) => 3,
        ScrollPart::Track(ScrollAxis::Horizontal) => 4,
        ScrollPart::Thumb(ScrollAxis::Horizontal) => 5,
    }
}

#[test]
fn view_scrolls_content_and_reports_measured_sizes() -> Result<(), TreeError> {
    let measure = |_: &TextRun| [0.0, 0.0];
    let content = || View::boxed().size(80.0, 400.0).fill([1.0; 4]);
    let mut state = ScrollViewState::new(ScrollAxes::Vertical);
    let mut reducer = ScrollView;

    let first = state
        .view_with(Theme::Light, Scale::Desktop, WINDOW, content(), tag)
        .build(&measure)?;
    let laid = compute(&first.tree, WINDOW);
    let measured = ScrollViewAction::measured(&first.tree, &laid, &first.targets, tag, 1.0);
    assert_eq!(
        measured,
        Some(ScrollViewAction::Measured {
            viewport: WINDOW,
            content: [80.0, 400.0],
        })
    );
    for action in measured
        .into_iter()
        .chain([ScrollViewAction::ScrollTo([0.0, 50.0])])
    {
        let _ = reducer.reduce(&mut state, action);
    }

    let built = state
        .view_with(Theme::Light, Scale::Desktop, WINDOW, content(), tag)
        .build(&measure)?;
    let layout = compute(&built.tree, WINDOW);
    let rect = |part: ScrollPart| {
        let wanted = tag(part);
        built
            .targets
            .iter()
            .find(|target| target.tag == wanted)
            .and_then(|target| layout.rects.get(built.tree.index(target.node)))
            .map(|rect| (rect.y, rect.height))
    };
    assert_eq!(rect(ScrollPart::Viewport), Some((0.0, 100.0)));
    assert_eq!(rect(ScrollPart::Content), Some((-50.0, 400.0)));

    let hit = |point| hit_test(&built.tree, &layout, &built.targets, point).map(|t| t.tag);
    assert_eq!(hit([96.0, 20.0]), Some(3));
    assert_eq!(hit([96.0, 5.0]), Some(2));
    assert_eq!(hit([10.0, 10.0]), Some(1));
    Ok(())
}

#[test]
fn bars_appear_only_for_overflowing_enabled_axes() {
    let count = |axes, content| {
        let state = run(axes, content, &[]);
        let view = state.view_with(Theme::Light, Scale::Desktop, WINDOW, View::empty(), tag);
        view.children.len()
    };
    assert_eq!(count(ScrollAxes::Vertical, [100.0, 400.0]), 2);
    assert_eq!(count(ScrollAxes::Vertical, [400.0, 100.0]), 1);
    assert_eq!(count(ScrollAxes::Both, [400.0, 400.0]), 3);
    assert_eq!(count(ScrollAxes::Both, [100.0, 100.0]), 1);
}

#[test]
fn accessibility_reports_enabled_axes() {
    let mut state = run(ScrollAxes::Vertical, [400.0, 300.0], &[]);
    state.offset = [0.0, 20.0];
    let node = state.accesskit_node();
    assert_eq!(node.role(), Role::ScrollView);
    assert_eq!(node.scroll_x(), None);
    assert_eq!(node.scroll_y(), Some(20.0));
    assert_eq!(node.scroll_y_min(), Some(0.0));
    assert_eq!(node.scroll_y_max(), Some(200.0));
}

#[test]
fn wheel_accumulates_target_and_glides_with_decay() {
    let mut state = ScrollViewState::new(ScrollAxes::Vertical);
    let mut reducer = ScrollView;
    let _ = reducer.reduce(
        &mut state,
        ScrollViewAction::Measured {
            viewport: WINDOW,
            content: BIG,
        },
    );
    let _ = reducer.reduce(&mut state, wheel(0.0, -50.0));
    let _ = reducer.reduce(&mut state, wheel(0.0, -50.0));
    assert!(close(state.offset[1], 0.0), "does not move immediately");
    assert!(
        close(state.target_offset[1], 100.0),
        "accumulates into the target"
    );
    assert!(state.animating());
    let v0 = state.velocity()[1];
    assert!(state.tick(Duration::from_millis(80)));
    assert!(close(state.offset[1], 63.212), "{}", state.offset[1]);
    assert!(state.velocity()[1] < v0, "velocity decays");
    assert!(!state.tick(Duration::from_secs(2)));
    assert!(close(state.offset[1], 100.0));
    assert!(!state.animating());
}

#[test]
fn glide_clamps_at_edges_and_drag_is_immediate() {
    let mut state = run(ScrollAxes::Vertical, BIG, &[]);
    let mut reducer = ScrollView;
    let _ = reducer.reduce(&mut state, wheel(0.0, -10_000.0));
    assert!(
        close(state.target_offset[1], 300.0),
        "target is clamped at the edge"
    );
    state.tick(Duration::from_secs(2));
    assert!(close(state.offset[1], 300.0));
    let _ = reducer.reduce(
        &mut state,
        ScrollViewAction::ThumbPress { axis: Y, grab: 5.0 },
    );
    let _ = reducer.reduce(
        &mut state,
        ScrollViewAction::ThumbDrag { axis: Y, pos: 45.0 },
    );
    assert!(close(state.offset[1], 160.0));
    assert!(close(state.target_offset[1], 160.0));
    assert!(!state.animating());
}

#[test]
fn reduced_motion_scrolls_immediately() {
    let mut state = ScrollViewState::new(ScrollAxes::Vertical)
        .with_motion_preference(MotionPreference::Reduced);
    let mut reducer = ScrollView;
    let _ = reducer.reduce(
        &mut state,
        ScrollViewAction::Measured {
            viewport: WINDOW,
            content: BIG,
        },
    );
    let _ = reducer.reduce(&mut state, wheel(0.0, -50.0));
    assert!(close(state.offset[1], 50.0));
    assert!(!state.animating());
}
