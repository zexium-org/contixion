//! `Widgets` のスクロール操作の実体。

use super::*;
use crate::host::Ui;
use crate::tokens::{Scale, Theme};
use crate::widgets::View;
use crate::widgets::view::Built;
use crate::widgets::{ScrollAxis, ScrollDir, ScrollPart, ScrollViewAction};
use contixion_input::Input;
use contixion_layout::Layout;

/// ページ全体のスクロール部品の窓へ `content` を入れた画面。`window` は窓の寸法 (論理 px)。
pub(super) fn page_body<W: Widgets + ?Sized>(
    app: &mut W,
    theme: Theme,
    scale: Scale,
    window: [f32; 2],
    content: View,
) -> View {
    let host = app
        .scroll_hosts()
        .iter()
        .copied()
        .find(|host| host.is_page());
    let scroll = host.and_then(|host| Some((host, app.widget_mut(host.slot)?.scrollable()?)));
    let [width, height] = window;
    match scroll {
        Some((host, scroll)) => {
            let tag = |part| host.tag(part);
            scroll
                .scroll_state()
                .view_with(theme, scale, window, content, tag)
        }
        None => View::clip()
            .size(width.max(0.0), height.max(0.0))
            .with(content),
    }
}

/// 全てのスクロール部品の窓と内容の寸法を、直前の配置から測って状態へ送る。状態が変わったら `true`。
pub(super) fn measure_scrolls<W: Widgets + ?Sized>(
    app: &mut W,
    built: &Built,
    layout: &Layout,
) -> bool {
    let sf = app.ui().dpi;
    app.scroll_hosts().iter().fold(false, |changed, host| {
        let tag = |part| host.tag(part);
        let Some(action) = ScrollViewAction::measured(&built.tree, layout, &built.targets, tag, sf)
        else {
            return changed;
        };
        let Some(scroll) = app.widget_mut(host.slot).and_then(Widget::scrollable) else {
            return changed;
        };
        let before = scroll.scroll_state().clone();
        scroll.scroll(action);
        changed || *scroll.scroll_state() != before
    })
}

/// 矢印・Page キーでページ全体を縦にスクロールする。消費したら `true`。
pub(super) fn scroll_page_key<W: Widgets + ?Sized>(app: &mut W, input: &Input) -> bool {
    let Input::Key { key, .. } = input else {
        return false;
    };
    let (Some(action), Some(slot)) = (
        scroll_key_action(*key, ScrollAxis::Vertical),
        app.page_slot(),
    ) else {
        return false;
    };
    app.send_scroll(slot, action);
    true
}

/// `hit` がスクロール部品なら、押下を処理して `true`。つまみは押した位置を記録し、トラックは 1 ページ動かす。
pub(super) fn press_scroll<W: Widgets + ?Sized>(
    app: &mut W,
    hosts: &[ScrollHost<W::Slot>],
    hit: Hit<W::Slot>,
) -> bool {
    let Some((host, part)) = ScrollHost::of(hosts, hit.slot, hit.item) else {
        return false;
    };
    let (pointer, dpi) = (app.ui().pointer, app.ui().dpi);
    let origin =
        |ui: &Ui<W::Slot>, part| ui.rect_of(host.slot, host.item(part)).map(|r| [r.x, r.y]);
    match part {
        ScrollPart::Thumb(axis) => {
            if let Some(at) = origin(app.ui(), part) {
                let grab = (along(axis, pointer) - along(axis, at)) / dpi;
                app.send_scroll(host.slot, ScrollViewAction::ThumbPress { axis, grab });
            }
        }
        ScrollPart::Track(axis) => {
            if let Some(at) = origin(app.ui(), ScrollPart::Thumb(axis)) {
                let dir = if along(axis, pointer) < along(axis, at) {
                    ScrollDir::Backward
                } else {
                    ScrollDir::Forward
                };
                app.send_scroll(host.slot, ScrollViewAction::Page { axis, dir });
            }
        }
        ScrollPart::Viewport | ScrollPart::Content => {}
    }
    true
}

/// 押下中の `hit` がスクロールのつまみなら、ポインタ位置へ動かして `true`。
pub(super) fn drag_scroll<W: Widgets + ?Sized>(
    app: &mut W,
    hosts: &[ScrollHost<W::Slot>],
    hit: Hit<W::Slot>,
    pointer: [f32; 2],
) -> bool {
    let Some((host, part)) = ScrollHost::of(hosts, hit.slot, hit.item) else {
        return false;
    };
    if let ScrollPart::Thumb(axis) = part
        && let Some(r) = app
            .ui()
            .rect_of(host.slot, host.item(ScrollPart::Track(axis)))
    {
        let pos = (along(axis, pointer) - along(axis, [r.x, r.y])) / app.ui().dpi;
        app.send_scroll(host.slot, ScrollViewAction::ThumbDrag { axis, pos });
    }
    true
}

pub(super) fn release_scrolls<W: Widgets + ?Sized>(app: &mut W, hosts: &[ScrollHost<W::Slot>]) {
    for host in hosts {
        app.send_scroll(host.slot, ScrollViewAction::ThumbRelease);
    }
}
