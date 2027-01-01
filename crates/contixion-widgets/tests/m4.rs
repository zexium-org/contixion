//! M4: placement, overlay stacking, and Menu hierarchy, typeahead and long menus.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use contixion_core::{EffectRunner, Reducer};
use contixion_layout::compute;
use contixion_runtime::{Executor, Manual};
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    Key, Menu, MenuAction, MenuItemData, MenuPart, MenuSite, MenuState, PopoverPlacement,
    ScrollViewAction, TextRun, View, place,
};
use contixion_widgets_extras::{OverlayLayer, OverlayStack, OverlayStackAction, OverlayStackState};

const VIEWPORT: [f32; 2] = [400.0, 300.0];
const SIZE: [f32; 2] = [100.0, 80.0];

fn measure(run: &TextRun) -> [f32; 2] {
    let width: f32 = run.text.chars().map(|_| run.size * 0.5).sum();
    [width, run.size * 1.3]
}

#[test]
fn place_table() {
    use PopoverPlacement::{Bottom, Left, Right, Top};
    let cases: [([f32; 4], PopoverPlacement, [f32; 2], PopoverPlacement); 14] = [
        ([100.0, 100.0, 40.0, 20.0], Bottom, [100.0, 122.0], Bottom),
        ([100.0, 150.0, 40.0, 20.0], Top, [100.0, 68.0], Top),
        ([150.0, 100.0, 40.0, 20.0], Right, [192.0, 100.0], Right),
        ([150.0, 100.0, 40.0, 20.0], Left, [48.0, 100.0], Left),
        ([100.0, 250.0, 40.0, 20.0], Bottom, [100.0, 168.0], Top),
        ([100.0, 20.0, 40.0, 20.0], Top, [100.0, 42.0], Bottom),
        ([320.0, 100.0, 40.0, 20.0], Right, [218.0, 100.0], Left),
        ([30.0, 100.0, 40.0, 20.0], Left, [72.0, 100.0], Right),
        ([100.0, 40.0, 40.0, 230.0], Bottom, [100.0, 220.0], Bottom),
        ([100.0, 10.0, 40.0, 285.0], Top, [100.0, 0.0], Top),
        ([350.0, 100.0, 40.0, 20.0], Bottom, [290.0, 122.0], Bottom),
        ([350.0, 100.0, 0.0, 20.0], Bottom, [250.0, 122.0], Bottom),
        ([100.0, 280.0, 40.0, 20.0], Right, [142.0, 220.0], Right),
        ([-50.0, 100.0, 20.0, 20.0], Bottom, [0.0, 122.0], Bottom),
    ];
    for (anchor, placement, position, used) in cases {
        let (got, got_used) = place(anchor, SIZE, VIEWPORT, placement, 2.0);
        assert_eq!(
            (got, got_used),
            (position, used),
            "{anchor:?} {placement:?}"
        );
    }
}

#[test]
fn place_pins_oversized_surface_and_survives_nan() {
    let huge = [500.0, 400.0];
    let (position, _) = place(
        [10.0, 10.0, 5.0, 5.0],
        huge,
        VIEWPORT,
        PopoverPlacement::Bottom,
        0.0,
    );
    assert_eq!(position, [0.0, 0.0]);
    let (position, _) = place([f32::NAN; 4], SIZE, VIEWPORT, PopoverPlacement::Bottom, 0.0);
    assert!(position[0] >= 0.0 && position[0] + SIZE[0] <= VIEWPORT[0]);
    assert!(position[1] >= 0.0 && position[1] + SIZE[1] <= VIEWPORT[1]);
}

#[test]
fn overlay_stack_closes_the_frontmost() {
    use OverlayStackAction::{Close, Escape, Open, OutsidePress};
    let layer = |id, modal| OverlayLayer { id, modal };
    let run = |actions: &[OverlayStackAction]| {
        let mut state = OverlayStackState::new();
        for action in actions {
            let _ = OverlayStack.reduce(&mut state, *action);
        }
        state
            .layers()
            .iter()
            .map(|layer| layer.id)
            .collect::<Vec<_>>()
    };
    let three = [
        Open(layer(1, false)),
        Open(layer(2, false)),
        Open(layer(3, false)),
    ];
    let with = |extra: OverlayStackAction| [&three[..], &[extra]].concat();
    assert_eq!(run(&with(Escape)), [1, 2]);
    assert_eq!(run(&with(OutsidePress { inside: Some(2) })), [1, 2]);
    assert_eq!(run(&with(OutsidePress { inside: Some(3) })), [1, 2, 3]);
    assert_eq!(run(&with(OutsidePress { inside: None })), Vec::<u32>::new());
    assert_eq!(run(&with(Close(2))), [1, 3]);
    let modal = [
        Open(layer(1, true)),
        Open(layer(2, false)),
        OutsidePress { inside: None },
    ];
    assert_eq!(run(&modal), [1]);
    let reopen = [
        Open(layer(1, false)),
        Open(layer(2, false)),
        Open(layer(1, false)),
    ];
    assert_eq!(run(&reopen), [2, 1]);
    assert_eq!(run(&[Open(layer(1, true)), Escape]), Vec::<u32>::new());
}

fn labelled(labels: &[&str]) -> MenuState {
    let mut state = MenuState::new();
    state.items = labels
        .iter()
        .map(|label| MenuItemData::new(*label))
        .collect();
    state
}

fn tag(part: MenuPart) -> u32 {
    match part {
        MenuPart::Item { level, index } => {
            1000 + u32::try_from(level * 100 + index).unwrap_or_default()
        }
        MenuPart::Scroll(_) => 1,
    }
}

const fn site(anchor: [f32; 4]) -> MenuSite {
    MenuSite {
        anchor,
        placement: PopoverPlacement::Bottom,
        offset: 0.0,
        viewport: [800.0, 600.0],
    }
}

#[test]
fn typeahead_buffer_clears_after_1000_ms_of_virtual_time() {
    let mut state = labelled(&["Apple", "Banana", "Berry", "Cherry"]);
    let effect = Menu.reduce(&mut state, MenuAction::Key(Key::Character('b')));
    assert_eq!(state.focused, Some(1));
    assert_eq!(state.typeahead(), "b");
    let _ = Menu.reduce(&mut state, MenuAction::Key(Key::Character('e')));
    assert_eq!(state.focused, Some(2));

    let manual = Manual::new();
    let executor = Executor::new(manual.clone());
    let out = Arc::new(Mutex::new(Vec::new()));
    let sink = out.clone();
    executor.run(
        effect,
        Arc::new(move |action| {
            sink.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(action);
        }),
    );
    manual.run_until_stalled();
    manual.advance(Duration::from_millis(999));
    assert!(
        out.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    );
    manual.advance(Duration::from_millis(1));
    let fired = out.lock().unwrap_or_else(PoisonError::into_inner).clone();
    assert_eq!(fired, [MenuAction::ClearTypeahead]);
    for action in fired {
        let _ = Menu.reduce(&mut state, action);
    }
    assert_eq!(state.typeahead(), "");
}

#[test]
fn non_character_keys_clear_the_typeahead_buffer() {
    let mut state = labelled(&["Bee", "Bat", "Cow"]);
    let _ = Menu.reduce(&mut state, MenuAction::Key(Key::Character('b')));
    assert_eq!(state.typeahead(), "b");
    let _ = Menu.reduce(&mut state, MenuAction::Key(Key::ArrowDown));
    assert_eq!(state.typeahead(), "");
    assert_eq!(state.focused, Some(1));
}

fn nested() -> MenuState {
    let mut state = MenuState::new();
    state.items = vec![MenuItemData::submenu(
        "More",
        vec![MenuItemData::new("Alpha")],
    )];
    state
}

#[test]
fn submenu_flips_to_the_left_at_the_screen_edge() {
    let mut state = nested();
    let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 0 });
    assert_eq!(state.open_submenu, [0]);
    let site = MenuSite {
        viewport: [400.0, 300.0],
        ..site([200.0, 10.0, 0.0, 0.0])
    };
    let views = state.levels(Theme::Light, Scale::Desktop, &measure, site, tag);
    assert_eq!(views.len(), 2);
    let x = |index: usize| {
        views
            .get(index)
            .map_or(f32::NAN, |view| view.layout.margin[0])
    };
    assert!((x(0) - 200.0).abs() < 1e-3);
    assert!(x(1) < x(0), "{} {}", x(1), x(0));
    let wide = state.levels(Theme::Light, Scale::Desktop, &measure, site_of_wide(), tag);
    let x = |index: usize| {
        wide.get(index)
            .map_or(f32::NAN, |view| view.layout.margin[0])
    };
    assert!(x(1) > x(0));
}

const fn site_of_wide() -> MenuSite {
    site([10.0, 10.0, 0.0, 0.0])
}

#[test]
fn levels_is_empty_of_submenus_when_none_is_open() {
    let state = nested();
    let views = state.levels(
        Theme::Dark,
        Scale::Mobile,
        &measure,
        site([0.0, 0.0, 0.0, 0.0]),
        tag,
    );
    assert_eq!(views.len(), 1);
}

#[test]
fn menu_min_width_is_180() -> Result<(), &'static str> {
    let state = labelled(&["A"]);
    let views = state.levels(Theme::Light, Scale::Desktop, &measure, site([0.0; 4]), tag);
    let page = views
        .into_iter()
        .fold(View::boxed().size(800.0, 600.0), View::with);
    let built = page.build(&measure).map_err(|_| "build")?;
    let layout = compute(&built.tree, [800.0, 600.0]);
    let surface = layout.rects.get(2).ok_or("surface")?;
    assert!((surface.width - 180.0).abs() < 1e-3);
    Ok(())
}

fn long_menu() -> MenuState {
    let mut state = labelled(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]);
    state.max_height = Some(100.0);
    state
}

#[test]
fn long_menu_is_limited_to_max_height_and_scrolls_to_focus() -> Result<(), &'static str> {
    let mut state = long_menu();
    let views = state.levels(Theme::Light, Scale::Desktop, &measure, site([0.0; 4]), tag);
    let page = views
        .into_iter()
        .fold(View::boxed().size(800.0, 600.0), View::with);
    let built = page.build(&measure).map_err(|_| "build")?;
    let layout = compute(&built.tree, [800.0, 600.0]);
    let surface = layout.rects.get(2).ok_or("surface")?;
    assert!((surface.height - 100.0).abs() < 1e-3);

    let measured = ScrollViewAction::Measured {
        viewport: [200.0, 98.0],
        content: [200.0, 328.0],
    };
    let _ = Menu.reduce(&mut state, MenuAction::Scroll(measured));
    let _ = Menu.reduce(&mut state, MenuAction::Key(Key::End));
    state.reveal_focused(Scale::Desktop);
    assert!(
        (state.scroll.offset[1] - 226.0).abs() < 1e-3,
        "{:?}",
        state.scroll.offset
    );
    Ok(())
}

#[test]
fn view_without_overlay_keeps_rows_as_direct_children() {
    let state = nested();
    let view = state.view(Theme::Light, Scale::Desktop);
    assert_eq!(view.children.len(), 1);
}
