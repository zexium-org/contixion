//! App shell driver: frames (blink, tick, compose, present) and input dispatch to `Handler`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use contixion_gpu::Gpu;
use contixion_layout::compute;
use contixion_platform::accesskit::{ActionRequest, TreeUpdate};
use contixion_platform::{
    ChildWindow, Cursor, Handler, Input, Modifiers, PlatformError, PointerButton, Waker, Window,
    WindowConfig, WindowKey,
};
use contixion_text::{FontSystem, Scene};
use contixion_widgets::num::{f64_f32, u32_f32};
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::view::{Built, View, token_color};
use contixion_widgets_core::{Lerp, MotionPreference, Tween, advance_tweens};

use crate::app::{Clock, Drawn, Gfx, GfxError, Lap, Typesetter, window_tree};
use crate::canvas::{CanvasEvent, CanvasInput, Grab};
use crate::editing::Editor;
use crate::virtual_list::Followup;
use crate::widget::{Capability, Hit, PointerEvent, SlotKey};
use crate::widgets::ScrollViewAction;

const ATLAS_SIDE: u32 = 2048;
const FRAME_PERIOD: Duration = Duration::from_millis(16);
const DRAG_IMAGE_SIZE: [f32; 2] = [96.0, 28.0];
const DRAG_IMAGE_OFFSET: f32 = 8.0;

/// Per-window shell state that carries no device brand; the branded `Gfx` values are owned by
/// the shell driver (`Hosted`), never by the app.
pub struct Chrome {
    compose_failed: bool,
    scene: Scene,
    pub(crate) typesetter: Typesetter,
    pub(crate) clock: Clock,
    pub motion: MotionPreference,
}

impl Chrome {
    #[must_use]
    pub fn new(fonts: FontSystem) -> Self {
        Self {
            compose_failed: false,
            scene: Scene::new(ATLAS_SIDE),
            typesetter: Typesetter::new(fonts),
            clock: Clock::new(),
            motion: MotionPreference::from_env(),
        }
    }

    fn report_compose(&mut self, stage: &str, error: &dyn std::fmt::Display) {
        if !self.compose_failed {
            eprintln!("{stage} error: {error}");
        }
        self.compose_failed = true;
    }
}

/// One frame's parts, stacked as header, scrolling content, footer, menus, drag image.
pub struct Parts {
    pub theme: Theme,
    pub bg: [f32; 4],
    pub header: View,
    pub header_h: f32,
    pub content: View,
    pub footer: View,
    pub footer_h: f32,
    pub drag_label: Option<String>,
}

fn drag_view(label: String, theme: Theme, scale: Scale, at: [f32; 2]) -> View {
    let [width, height] = DRAG_IMAGE_SIZE;
    View::row()
        .size(width, height)
        .radius(6.0)
        .fill(token_color("accent-background-color-default", theme, scale))
        .align_center()
        .justify_center()
        .at(at[0] + DRAG_IMAGE_OFFSET, at[1] + DRAG_IMAGE_OFFSET)
        .with(View::text(
            label,
            13.0,
            500.0,
            token_color("static-white-text-color", theme, scale),
        ))
}

pub trait Shell: Editor + 'static {
    const LABEL: &'static str;

    fn parts(&mut self, viewport: [f32; 2]) -> Parts;

    /// Called right after a window's `Gfx` is created, for initial setup such as `set_image`.
    /// The device brand `'d` is scoped to the shell driver, so branded values (device, queue,
    /// textures) cannot be stored in `Self`.
    fn configure_gfx<'d>(&mut self, _gfx: &mut Gfx<'d>) {}

    fn tick(&mut self, _lap: Lap) {}

    fn animating(&self) -> bool {
        false
    }

    fn motion_preference(&self) -> MotionPreference {
        self.ui().motion
    }

    fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.ui_mut().set_motion_preference(preference);
        self.chrome_mut().motion = preference;
    }

    fn advance_tweens<T: Lerp>(&mut self, tweens: &mut [Tween<T>], lap: Lap) -> bool {
        advance_tweens(tweens, lap.elapsed)
    }

    fn reflow(&mut self) {}

    fn row_drag_kind(&self, _slot: Self::Slot) -> Option<u32> {
        None
    }

    fn hover_page(&mut self, inside: bool) {
        self.scroll_page(ScrollViewAction::SetHovered(inside));
    }

    fn reset_and_apply(&mut self, window: &Window) {
        for event in self.reset_input(window) {
            self.apply(window, event);
        }
    }

    fn press_chrome(&mut self, _window: &Window, _point: [f32; 2]) -> bool {
        false
    }

    fn secondary_pressed(&mut self, _window: &Window, _hit: Hit<Self::Slot>) -> bool {
        false
    }

    fn dragged(&mut self, _window: &Window, _hit: Hit<Self::Slot>) {}

    fn wheel_widget(&mut self, _hit: Hit<Self::Slot>, _delta: [f32; 2]) -> bool {
        false
    }
    fn row_clicked(&mut self, _window: &Window, _hit: Hit<Self::Slot>) {}
    fn drag_ended(&mut self, _window: &Window, _hit: Hit<Self::Slot>) {}

    fn apply(&mut self, _window: &Window, _event: PointerEvent<Self::Slot>) {}

    fn accept_files(&mut self, _paths: &[PathBuf]) {}

    fn canvas(&mut self, _window: &Window, _event: CanvasEvent<Self::Slot>) {}

    fn menu_picked(&mut self, _window: &Window, _slot: Self::Slot, _path: &[usize]) {}

    /// Not called while a menu surface is open.
    fn intercept_key(&mut self, _window: &Window, _input: &Input) -> bool {
        false
    }

    fn focus_moved(&mut self, _from: Option<Self::Slot>) {}

    fn cursor(&self) -> Cursor {
        Cursor::Default
    }

    fn wake(&mut self, _window: &Window) {}

    fn close_requested(&mut self) -> bool {
        true
    }

    fn finished(&self) -> bool {
        false
    }

    fn windows(&mut self) -> Vec<ChildWindow> {
        Vec::new()
    }

    /// Apps with child windows must point `ui`, `chrome` and `editing` at `window`.
    fn activate(&mut self, _window: WindowKey) {}

    fn close_window(&mut self, _window: WindowKey) {}

    fn moved(&mut self, _window: &Window) {}

    fn window_closed(&mut self, _window: WindowKey) {}

    fn unhandled(&mut self, _window: &Window, _input: &Input) {}
}

/// If measurement changes state, rebuilds once.
fn compose<A: Shell>(app: &mut A, size: [u32; 2], sf: f32) -> Option<()> {
    app.ui_mut().dpi = sf;
    let viewport @ [lw, lh] = size.map(|side| u32_f32(side) / sf);
    let extent = size.map(u32_f32);
    let scale = app.scale();
    let mut retry = true;
    loop {
        let Parts {
            theme,
            bg,
            header,
            header_h,
            content,
            footer,
            footer_h,
            drag_label,
        } = app.parts(viewport);
        let at = app.ui().pointer.map(|axis| axis / sf);
        let drag_image = drag_label.map(|label| drag_view(label, theme, scale, at));
        let popups = app.popups();
        let body = app.page_body(theme, scale, [lw, lh - header_h - footer_h], content);
        let composed = app.chrome_mut().typesetter.measuring(|measure| {
            let screen = View::boxed()
                .size(lw, lh)
                .fill(bg)
                .with(body.at(0.0, header_h))
                .with(header)
                .with(footer)
                .with_all(popups.views(theme, scale, measure, viewport))
                .with_all(drag_image)
                .scaled(sf);
            screen.build(measure).map(|built| {
                let layout = compute(&built.tree, extent);
                (built, layout)
            })
        });
        let (built, layout) = match composed {
            Ok(composed) => composed,
            Err(error) => {
                app.chrome_mut().report_compose("layout", &error);
                return None;
            }
        };
        if app.measure_scrolls(&built, &layout) && retry {
            retry = false;
            continue;
        }
        let chrome = app.chrome_mut();
        chrome.scene.clear();
        let drawn = Drawn {
            tree: &built.tree,
            layout: &layout,
            placed: &built.placed,
            icons: &built.icons,
        };
        match chrome.typesetter.push_scene(&mut chrome.scene, &drawn) {
            Ok(()) => chrome.compose_failed = false,
            Err(error) => chrome.report_compose("scene", &error),
        }
        let band = [header_h * sf, footer_h.mul_add(-sf, u32_f32(size[1]))];
        let Built { tree, targets, .. } = built;
        app.ui_mut().install(tree, layout, targets, band);
        return Some(());
    }
}

/// Reports surface failures once until a success.
fn report_gfx(failed: &mut bool, result: Result<bool, GfxError>) {
    match result {
        Ok(_) => *failed = false,
        Err(error) => {
            if !*failed {
                eprintln!("gpu present error: {error}");
            }
            *failed = true;
        }
    }
}

/// Composes one frame and presents it through `gfx` when the window has one.
fn frame<'d, A: Shell>(
    app: &mut A,
    gfx: Option<&mut Gfx<'d>>,
    gfx_failed: &mut bool,
    window: &Window,
) {
    app.blink();
    let lap = app.chrome_mut().clock.lap();
    app.tick_surfaces(lap.elapsed);
    app.tick_scrolls(lap.elapsed);
    let preference = app.ui().motion;
    app.editing_mut().scroll.tick(lap.elapsed, preference);
    app.tick(lap);
    let size = window.size();
    let sf = f64_f32(window.scale_factor());
    if compose(app, size, sf).is_none() {
        return;
    }
    if app.fit_edit_scroll() && compose(app, size, sf).is_none() {
        return;
    }
    app.place_ime(window);
    let Some(tree) = app.ui_mut().tree.take() else {
        return;
    };
    if let Some(gfx) = gfx {
        let result = gfx.present(&tree, size, &app.chrome_mut().scene);
        report_gfx(gfx_failed, result);
    }
    app.ui_mut().tree = Some(tree);
}

fn send_canvas<A: Shell>(
    app: &mut A,
    window: &Window,
    slot: A::Slot,
    item: Option<usize>,
    input: CanvasInput,
) {
    let (at, modifiers) = (app.ui().pointer_at(), app.ui().modifiers);
    app.canvas(
        window,
        CanvasEvent {
            slot,
            item,
            at,
            modifiers,
            input,
        },
    );
}

fn press_canvas<A: Shell>(app: &mut A, window: &Window, hit: Hit<A::Slot>, button: PointerButton) {
    app.dismiss_outside(Some(hit));
    app.dismiss_dropdowns(Some(hit.slot));
    app.focus_on_press(window, Some(hit));
    notify_focus(app);
    let at = app.ui().pointer_at();
    let grab = Grab {
        slot: hit.slot,
        item: hit.item,
        button,
    };
    if let Some(clicks) = app.ui_mut().canvas.press(grab, at, Instant::now()) {
        let input = CanvasInput::Press { button, clicks };
        send_canvas(app, window, hit.slot, hit.item, input);
    }
}

fn notify_focus<A: Shell>(app: &mut A) {
    let ui = app.ui_mut();
    if ui.focus != ui.notified_focus {
        let from = std::mem::replace(&mut ui.notified_focus, ui.focus);
        app.focus_moved(from);
    }
}

fn canvas_hit<A: Shell>(app: &A) -> Option<Hit<A::Slot>> {
    app.ui()
        .hit_at(app.ui().pointer)
        .filter(|hit| hit.slot.can(Capability::Canvas))
}

fn press<A: Shell>(app: &mut A, window: &Window, shift: bool) {
    let point = app.ui().pointer;
    if app.press_chrome(window, point) {
        return;
    }
    let hit = app.ui().hit_at(point);
    match app.pointer_pressed(window, hit, shift) {
        Some(PointerEvent::Rows(hit)) => press_rows(app, hit),
        Some(event) => app.apply(window, event),
        None => {}
    }
    // Some widgets move to the pressed position, so notify before moving too.
    if let Some(held) = dragging(app) {
        app.dragged(window, held);
    }
}

fn press_rows<A: Shell>(app: &mut A, hit: Hit<A::Slot>) {
    if app.click_row(hit) == Followup::Reflow {
        app.reflow();
    }
    if let Some(kind) = app.row_drag_kind(hit.slot) {
        app.begin_row_drag(hit, kind);
    }
}

fn dragging<A: Shell>(app: &A) -> Option<Hit<A::Slot>> {
    app.ui()
        .captured()
        .filter(|hit| hit.slot.can(Capability::Drag))
}

fn release<A: Shell>(app: &mut A, window: &Window) {
    let held = dragging(app);
    let under = app.ui().hit_at(app.ui().pointer);
    let row = app.ui().captured().filter(|held| {
        held.slot.can(Capability::Virtual)
            && under.is_some_and(|hit| hit.slot == held.slot && hit.item == held.item)
    });
    for event in app.pointer_released() {
        app.apply(window, event);
    }
    if let Some(row) = row {
        app.row_clicked(window, row);
    }
    if let Some(held) = held {
        app.drag_ended(window, held);
    }
}

fn moved<A: Shell>(app: &mut A, window: &Window) {
    let point = app.ui().pointer;
    let inside = app.ui().in_band(point);
    app.hover_page(inside);
    let hit = app.ui().hit_at(point);
    app.pointer_moved(hit);
    if let Some(held) = dragging(app) {
        app.dragged(window, held);
    }
    if let Some(Grab { slot, item, button }) = app.ui().canvas.grab() {
        send_canvas(app, window, slot, item, CanvasInput::Drag { button });
    } else if let Some(hit) = canvas_hit(app) {
        send_canvas(app, window, hit.slot, hit.item, CanvasInput::Hover);
    }
}

fn pointer_button<A: Shell>(
    app: &mut A,
    window: &Window,
    button: PointerButton,
    pressed: bool,
    modifiers: Modifiers,
) {
    app.ui_mut().modifiers = modifiers;
    if pressed {
        if let Some(hit) = canvas_hit(app) {
            return press_canvas(app, window, hit, button);
        }
    } else if let Some(Grab { slot, item, button }) = app.ui_mut().canvas.release(button) {
        return send_canvas(app, window, slot, item, CanvasInput::Release { button });
    }
    match (button, pressed) {
        (PointerButton::Primary, true) => press(app, window, modifiers.shift),
        (PointerButton::Primary, false) => release(app, window),
        (PointerButton::Secondary, true) => {
            let hit = app.ui().hit_at(app.ui().pointer);
            if !hit.is_some_and(|hit| app.secondary_pressed(window, hit)) {
                app.press_secondary(hit);
            }
        }
        _ => {}
    }
}

fn dispatch<'d, A: Shell>(
    app: &mut A,
    gfx: Option<&mut Gfx<'d>>,
    gfx_failed: &mut bool,
    window: &Window,
    input: Input,
) {
    match input {
        Input::Resized { width, height } => {
            if let Some(gfx) = gfx {
                let result = gfx.resize([width, height]).map(|()| true);
                report_gfx(gfx_failed, result);
            }
        }
        Input::FileHovered { .. } => app.file_hover(true),
        Input::FileHoverCancelled => app.file_hover(false),
        Input::FileDropped { paths } => {
            let accepted = app.file_drop(&paths);
            app.accept_files(accepted);
        }
        Input::PointerMoved { x, y } => {
            app.ui_mut().pointer = [x, y];
            moved(app, window);
        }
        Input::PointerButton {
            button,
            pressed,
            modifiers,
        } => pointer_button(app, window, button, pressed, modifiers),
        Input::Wheel { dx, dy, modifiers } => {
            app.ui_mut().modifiers = modifiers;
            match canvas_hit(app) {
                Some(hit) => {
                    let input = CanvasInput::Wheel { delta: [dx, dy] };
                    send_canvas(app, window, hit.slot, hit.item, input);
                }
                None => {
                    let hit = app.ui().hit_at(app.ui().pointer);
                    if !hit.is_some_and(|hit| app.wheel_widget(hit, [dx, dy])) {
                        app.wheel(dx, dy);
                    }
                }
            }
        }
        Input::Modifiers(modifiers) => app.ui_mut().modifiers = modifiers,
        other => app.unhandled(window, &other),
    }
}

fn route<'d, A: Shell>(
    app: &mut A,
    gfx: Option<&mut Gfx<'d>>,
    gfx_failed: &mut bool,
    window: &Window,
    input: Input,
) {
    if !matches!(
        input,
        Input::PointerMoved { .. } | Input::Resized { .. } | Input::Focus(_) | Input::Modifiers(_)
    ) {
        app.chrome_mut().clock.touch();
    }
    let intercepted = matches!(input, Input::Key { .. } | Input::Text(_))
        && app.ui().layers.host.frontmost().is_none()
        && !app.composing()
        && app.intercept_key(window, &input);
    if !intercepted && !app.route_key(window, &input, A::reflow) {
        dispatch(app, gfx, gfx_failed, window, input);
    }
    if let Some((slot, path)) = app.ui_mut().layers.picked.take() {
        app.menu_picked(window, slot, &path);
    }
    notify_focus(app);
}

/// Owns the device brand `'d` and every window's `Gfx`, keeping both out of the app type.
/// `gpu` is `None` when no GPU is available: the app still runs, without drawing.
struct Hosted<'d, A> {
    app: A,
    gpu: Option<Gpu<'d>>,
    gfx: HashMap<WindowKey, Gfx<'d>>,
    gfx_failed: bool,
    cursors: HashMap<WindowKey, Cursor>,
}

impl<A: Shell> Hosted<'_, A> {
    fn surface_deadline(&mut self) -> Option<Instant> {
        let blink = self
            .app
            .ui()
            .focus
            .is_some_and(|slot| slot.can(Capability::Ime));
        let animate = (self.app.animating()
            || self.app.surfaces_animating()
            || self.app.scrolls_animating()
            || self.app.editing().scroll.animating()
            || self.app.ui().drag.pending())
        .then_some(FRAME_PERIOD);
        self.app.chrome_mut().clock.deadline(blink, animate)
    }
}

impl<A: Shell> Handler for Hosted<'_, A> {
    fn ready(&mut self, window: &Window) {
        self.app.activate(window.key());
        self.cursors.insert(window.key(), Cursor::Default);
        if self.gfx.contains_key(&window.key()) {
            return;
        }
        let Some(gpu) = &self.gpu else {
            return;
        };
        // Policy: the app starts without drawing if the GPU is unavailable; report it once here.
        match Gfx::open(gpu, window) {
            Ok(mut gfx) => {
                self.app.configure_gfx(&mut gfx);
                self.gfx.insert(window.key(), gfx);
            }
            Err(error) => eprintln!("gpu init error: {error}"),
        }
    }

    fn input(&mut self, window: &Window, input: Input) {
        self.app.activate(window.key());
        route(
            &mut self.app,
            self.gfx.get_mut(&window.key()),
            &mut self.gfx_failed,
            window,
            input,
        );
        let cursor = self.app.cursor();
        if self.cursors.insert(window.key(), cursor) != Some(cursor) {
            window.set_cursor(cursor);
        }
    }

    fn wake(&mut self, window: &Window) {
        self.app.activate(window.key());
        self.app.wake(window);
    }

    fn children(&mut self) -> Vec<ChildWindow> {
        self.app.windows()
    }

    fn moved(&mut self, window: &Window) {
        self.app.activate(window.key());
        self.app.moved(window);
    }

    fn closed(&mut self, window: &Window) {
        self.gfx.remove(&window.key());
        self.cursors.remove(&window.key());
        self.app.window_closed(window.key());
    }

    fn close_requested(&mut self, window: &Window) -> bool {
        self.app.activate(window.key());
        if window.key() == WindowKey::MAIN {
            self.app.close_requested()
        } else {
            self.app.close_window(window.key());
            false
        }
    }

    fn finished(&self) -> bool {
        self.app.finished()
    }

    fn redraw(&mut self, window: &Window) {
        self.app.activate(window.key());
        frame(
            &mut self.app,
            self.gfx.get_mut(&window.key()),
            &mut self.gfx_failed,
            window,
        );
    }

    fn accessibility_tree(&mut self) -> TreeUpdate {
        window_tree(A::LABEL)
    }

    fn access_action(&mut self, _window: &Window, _request: ActionRequest) {}

    fn deadline(&mut self) -> Option<Instant> {
        let keys: Vec<WindowKey> = self.cursors.keys().copied().collect();
        keys.into_iter()
            .filter_map(|key| {
                self.app.activate(key);
                self.surface_deadline()
            })
            .min()
    }
}

fn launch<'d, A: Shell>(
    config: WindowConfig,
    make: impl FnOnce(Waker) -> A,
    gpu: Option<Gpu<'d>>,
) -> Result<(), PlatformError> {
    contixion_platform::run(config, |waker| Hosted {
        app: make(waker),
        gpu,
        gfx: HashMap::new(),
        gfx_failed: false,
        cursors: HashMap::new(),
    })
}

pub fn run<A: Shell>(
    config: WindowConfig,
    make: impl FnOnce(Waker) -> A,
) -> Result<(), PlatformError> {
    // `config`/`make` can be used only once, so park them: if GPU creation fails before the
    // `Gpu::with` closure runs, they are still there for the no-GPU fallback.
    let pending = Rc::new(RefCell::new(Some((config, make))));
    let attempt = Rc::clone(&pending);
    match Gpu::with(move |gpu| {
        let (config, make) = attempt
            .borrow_mut()
            .take()
            .expect("launch inputs are used once");
        launch(config, make, Some(gpu))
    }) {
        Ok(result) => result,
        Err(error) => {
            // Policy: the app starts without drawing if the GPU is unavailable.
            eprintln!("gpu init error: {error}");
            let (config, make) = pending
                .borrow_mut()
                .take()
                .expect("gpu creation failed before launch");
            launch(config, make, None)
        }
    }
}
