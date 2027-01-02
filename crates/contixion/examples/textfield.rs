//! Minimal textfield example.
//!
//! `cargo run -p contixion --example textfield --features gpu,platform`

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use contixion::core::{Effect, EffectRunner, Store};
use contixion::gpu::{Gpu, Presenter, Renderer};
use contixion::layout::{LayoutNode, NodeId, Paint, Tree, TreeBuilder, TreeError};
use contixion::platform::accessibility::{TextField, actions_for_request, text_field_tree};
use contixion::platform::accesskit::{ActionRequest, TreeUpdate};
use contixion::platform::blink::{caret_visible, until_toggle};
use contixion::platform::{
    Handler, Input, PlatformError, PointerButton, SystemClipboard, TextInput, TextInputAction,
    TextInputState, Waker, Window, WindowConfig, action_for, clipboard_command, run, run_command,
};
use contixion::text::{FontSystem, Scene, ShapedLine, Shaper, TextStyle};
use unicode_segmentation::UnicodeSegmentation;

const BACKGROUND: [f32; 4] = [0.94, 0.94, 0.94, 1.0];
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const BORDER: [f32; 4] = [0.55, 0.55, 0.55, 1.0];
const SELECTION: [f32; 4] = [0.6, 0.75, 1.0, 1.0];
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const CLEAR: [f32; 4] = [0.0; 4];

struct Discard;

impl EffectRunner<TextInputAction> for Discard {
    fn run(&self, _: Effect<TextInputAction>, _: Arc<dyn Fn(TextInputAction) + Send + Sync>) {}
}

struct Geometry {
    field: [f32; 4],
    origin_x: f32,
    line: ShapedLine,
}

impl Geometry {
    /// Assumes left-to-right text where logical order equals visual order.
    fn x_of(&self, byte: usize) -> f32 {
        let x = self
            .line
            .glyphs
            .iter()
            .find(|g| g.cluster as usize >= byte)
            .map_or(self.line.width, |g| g.x);
        self.origin_x + x
    }

    fn hit(&self, text: &str, x: f32) -> usize {
        text.grapheme_indices(true)
            .map(|(i, _)| i)
            .chain([text.len()])
            .min_by(|a, b| {
                (self.x_of(*a) - x)
                    .abs()
                    .total_cmp(&(self.x_of(*b) - x).abs())
            })
            .unwrap_or(0)
    }
}

struct App<'d> {
    store: Store<TextInput>,
    fonts: FontSystem,
    shaper: Shaper,
    scene: Scene,
    gpu: Option<Gpu<'d>>,
    surface: Option<(Renderer<'d>, Presenter<'d, Window>)>,
    geometry: Option<Geometry>,
    pointer: [f32; 2],
    focused: bool,
    dragging: bool,
    clipboard: Option<SystemClipboard>,
    last_input: Instant,
}

struct FieldTree<'a> {
    geometry: &'a Geometry,
    selection: std::ops::Range<usize>,
    preedit: Option<&'a std::ops::Range<usize>>,
    emphasis: Option<&'a std::ops::Range<usize>>,
    caret: Option<usize>,
    caret_visible: bool,
    scale: f32,
    field: [f32; 4],
    border: f32,
    inner: [f32; 2],
    top: f32,
    bottom: f32,
    baseline: f32,
}

impl FieldTree<'_> {
    fn build(&self) -> Result<(Tree, NodeId), TreeError> {
        let [fx, fy, fw, fh] = self.field;
        let (inner, top, bottom, scale) = (self.inner, self.top, self.bottom, self.scale);
        let geometry = self.geometry;
        let child = |x: f32, y: f32, width: f32, height: f32| LayoutNode {
            size: [width, height],
            margin: [(x - inner[0]).max(0.0), (y - inner[1]).max(0.0), 0.0, 0.0],
            ..LayoutNode::default()
        };
        let mut tree = TreeBuilder::new(LayoutNode::default(), Paint::solid(BACKGROUND));
        let root = tree.root();
        let field = tree.add(
            root,
            LayoutNode {
                size: [fw, fh],
                margin: [fx, fy, 0.0, 0.0],
                border: [self.border; 4],
                ..LayoutNode::default()
            },
            Paint {
                border_color: BORDER,
                corner_radius: [6.0 * scale; 4],
                ..Paint::solid(WHITE)
            },
        )?;
        let (sx0, sx1) = selection_span(geometry, self.selection.clone(), self.preedit.is_some());
        tree.add(
            field,
            child(sx0, top, sx1 - sx0, bottom - top),
            Paint::solid(SELECTION),
        )?;
        let range = |r: Option<&std::ops::Range<usize>>, thickness: f32| {
            r.map_or_else(
                || (child(0.0, 0.0, 0.0, 0.0), CLEAR),
                |r| {
                    let (x0, x1) = (geometry.x_of(r.start), geometry.x_of(r.end));
                    (
                        child(
                            x0,
                            3.0f32.mul_add(scale, self.baseline),
                            x1 - x0,
                            thickness * scale,
                        ),
                        BLACK,
                    )
                },
            )
        };
        let (node, color) = range(self.preedit, 1.0);
        tree.add(field, node, Paint::solid(color))?;
        let (node, color) = range(self.emphasis, 2.0);
        tree.add(field, node, Paint::solid(color))?;
        let text = tree.add(field, child(0.0, 0.0, 0.0, 0.0), Paint::solid(CLEAR))?;
        let (cx, cw) = caret_span(geometry, self.caret, self.caret_visible, scale);
        tree.add(field, child(cx, top, cw, bottom - top), Paint::solid(BLACK))?;
        Ok((tree.build()?, text))
    }
}

impl App<'_> {
    fn frame(&mut self, window: &Window) {
        let Some((renderer, presenter)) = &mut self.surface else {
            return;
        };
        let scale = f64_f32(window.scale_factor());
        let [w, h] = window.size();
        let state = self.store.state();
        let composition = state.composition();
        let style = text_style(scale);
        let Ok(line) = self
            .shaper
            .shape(&mut self.fonts, &composition.text, &style)
        else {
            return;
        };
        let (fx, fy, fh, b) = (24.0 * scale, 24.0 * scale, 40.0 * scale, scale);
        let fw = 2.0f32.mul_add(-fx, u32_f32(w)).max(1.0);
        let inner = [fx + b, fy + b];
        let origin_x = 12.0f32.mul_add(scale, fx);
        let baseline = fy + (fh - line.ascent - line.descent) / 2.0 + line.ascent;
        let geometry = Geometry {
            field: [fx, fy, fx + fw, fy + fh],
            origin_x,
            line,
        };

        let (top, bottom) = (6.0f32.mul_add(scale, fy), 6.0f32.mul_add(-scale, fy + fh));
        let Ok((tree, text)) = (FieldTree {
            geometry: &geometry,
            selection: state.selection(),
            preedit: composition.preedit.as_ref(),
            emphasis: composition.emphasis.as_ref(),
            caret: composition.caret,
            caret_visible: caret_visible(self.last_input.elapsed()),
            scale,
            field: [fx, fy, fw, fh],
            border: b,
            inner,
            top,
            bottom,
            baseline,
        })
        .build() else {
            return;
        };

        self.scene.clear();
        let clip = [inner[0], inner[1], fx + fw - b, fy + fh - b];
        let Ok(text_node) = u32::try_from(tree.index(text)) else {
            return;
        };
        let pushed = self.scene.push_line(
            &self.fonts,
            &geometry.line,
            [origin_x, baseline],
            BLACK,
            clip,
            text_node,
        );
        if pushed.is_err() {
            return;
        }
        if renderer
            .load_with_text(&tree, [w, h], Some(&self.scene))
            .is_err()
        {
            return;
        }
        if renderer.draw().is_err() {
            return;
        }
        if presenter.present(renderer).is_err() {
            return;
        }

        let anchor = geometry.x_of(composition.ime_anchor());
        window.set_ime_cursor_area([anchor, top, anchor + 1.0, bottom]);
        self.geometry = Some(geometry);
    }

    fn send(&mut self, action: TextInputAction) {
        self.store.send(action);
    }

    fn pointer_in_field(&self) -> bool {
        self.geometry.as_ref().is_some_and(|g| {
            let [x0, y0, x1, y1] = g.field;
            let [x, y] = self.pointer;
            (x0..=x1).contains(&x) && (y0..=y1).contains(&y)
        })
    }

    fn select_to_pointer(&mut self, extend: bool) {
        let Some(geometry) = &self.geometry else {
            return;
        };
        let index = geometry.hit(&self.store.state().text, self.pointer[0]);
        self.send(TextInputAction::SetCursor { index, extend });
    }
}

impl Handler for App<'_> {
    fn ready(&mut self, window: &Window) {
        window.set_ime_allowed(true);
        let Some(gpu) = &self.gpu else {
            return;
        };
        match gpu.presenter(window.clone(), window.size()) {
            Ok(presenter) => match Renderer::new(gpu.device.clone(), gpu.queue.clone()) {
                Ok(renderer) => self.surface = Some((renderer, presenter)),
                Err(error) => eprintln!("gpu: {error}"),
            },
            Err(error) => eprintln!("gpu: {error}"),
        }
    }

    fn input(&mut self, _: &Window, input: Input) {
        match &input {
            Input::Resized { width, height } => {
                if let Some((_, presenter)) = &mut self.surface
                    && let Err(error) = presenter.resize([*width, *height])
                {
                    eprintln!("gpu resize: {error}");
                }
            }
            Input::Focus(focused) => self.focused = *focused,
            Input::PointerMoved { x, y } => {
                self.pointer = [*x, *y];
                if self.dragging {
                    self.select_to_pointer(true);
                }
            }
            Input::PointerButton {
                button: PointerButton::Primary,
                pressed,
                modifiers,
            } => {
                self.dragging = false;
                if *pressed && self.pointer_in_field() {
                    self.dragging = true;
                    self.select_to_pointer(modifiers.shift);
                }
            }
            _ => {}
        }
        if !matches!(
            input,
            Input::PointerMoved { .. } | Input::Resized { .. } | Input::Focus(_)
        ) {
            self.last_input = Instant::now();
        }
        if let Some(command) = clipboard_command(&input) {
            if self.clipboard.is_none() {
                match SystemClipboard::new() {
                    Ok(clipboard) => self.clipboard = Some(clipboard),
                    Err(error) => eprintln!("clipboard: {error}"),
                }
            }
            if let Some(clipboard) = &mut self.clipboard {
                match run_command(command, self.store.state(), clipboard, false) {
                    Ok(actions) => {
                        for action in actions {
                            self.send(action);
                        }
                    }
                    Err(error) => eprintln!("clipboard: {error}"),
                }
            }
        } else if let Some(action) = action_for(&input, false) {
            self.send(action);
        }
    }

    fn wake(&mut self, _: &Window) {
        self.store.drain();
    }

    fn redraw(&mut self, window: &Window) {
        self.frame(window);
    }

    fn deadline(&mut self) -> Option<Instant> {
        let wait: Duration = until_toggle(self.last_input.elapsed());
        Some(Instant::now() + wait)
    }

    fn accessibility_tree(&mut self) -> TreeUpdate {
        let bounds = self.geometry.as_ref().map_or([0.0; 4], |g| g.field);
        text_field_tree(
            &TextField {
                label: "Text",
                bounds,
                focused: self.focused,
            },
            self.store.state(),
        )
    }

    fn access_action(&mut self, _: &Window, request: ActionRequest) {
        for action in actions_for_request(&request, self.store.state()) {
            self.send(action);
        }
    }
}

fn launch<'d>(fonts: FontSystem, gpu: Option<Gpu<'d>>) -> Result<(), PlatformError> {
    run(
        WindowConfig {
            title: "contixion textfield".into(),
            size: [640, 160],
            position: None,
        },
        move |waker: Waker| App {
            store: Store::with_waker(
                TextInput,
                TextInputState::default(),
                Arc::new(Discard),
                waker.into_fn(),
            ),
            fonts,
            shaper: Shaper::new(),
            scene: Scene::new(2048),
            gpu,
            surface: None,
            geometry: None,
            pointer: [0.0; 2],
            focused: true,
            dragging: false,
            clipboard: None,
            last_input: Instant::now(),
        },
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `fonts` can be moved only once, so park it: if GPU creation fails before the
    // `Gpu::with` closure runs, it is still there for the no-GPU fallback.
    let pending = Rc::new(RefCell::new(Some(FontSystem::system()?)));
    let attempt = Rc::clone(&pending);
    match Gpu::with(move |gpu| {
        let fonts = attempt
            .borrow_mut()
            .take()
            .expect("launch inputs are used once");
        launch(fonts, Some(gpu))
    }) {
        Ok(result) => result?,
        Err(error) => {
            eprintln!("gpu: {error}");
            let fonts = pending
                .borrow_mut()
                .take()
                .expect("gpu creation failed before launch");
            launch(fonts, None)?;
        }
    }
    Ok(())
}

fn selection_span(
    geometry: &Geometry,
    selection: std::ops::Range<usize>,
    composing: bool,
) -> (f32, f32) {
    if composing {
        (0.0, 0.0)
    } else {
        (geometry.x_of(selection.start), geometry.x_of(selection.end))
    }
}

fn caret_span(geometry: &Geometry, caret: Option<usize>, visible: bool, scale: f32) -> (f32, f32) {
    caret
        .filter(|_| visible)
        .map(|index| geometry.x_of(index))
        .map_or((0.0, 0.0), |x| (x, 1.5 * scale))
}

fn text_style(scale: f32) -> TextStyle {
    TextStyle {
        size: 16.0 * scale,
        ..TextStyle::default()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "scale factor fits in f32 precision"
)]
const fn f64_f32(value: f64) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "window size is at most 2^24, exact in f32"
)]
const fn u32_f32(value: u32) -> f32 {
    value as f32
}
