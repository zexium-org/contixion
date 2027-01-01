//! アプリ殻の駆動: フレーム (blink・tick・compose・present) と、`Handler` への入力配送。
//! アプリが渡すのは `Shell` の固有部分 (1 フレームの部品 `Parts`、出来事の結線) だけ。

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use contixion_gpu::{Device, Queue, Texture};
use contixion_layout::{Tree, compute};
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

use crate::app::{Clock, Drawn, Gfx, Lap, Typesetter, window_tree};
use crate::canvas::{CanvasEvent, CanvasInput, Grab};
use crate::editing::Editor;
use crate::virtual_list::Followup;
use crate::widget::{Capability, Hit, PointerEvent, SlotKey};
use crate::widgets::ScrollViewAction;

/// 場面の文字・アイコン atlas の一辺 (px)。
const ATLAS_SIDE: u32 = 2048;
/// 動きのある間の再描画周期。
const FRAME_PERIOD: Duration = Duration::from_millis(16);
/// ドラッグ像の寸法 (論理 px)。
const DRAG_IMAGE_SIZE: [f32; 2] = [96.0, 28.0];
/// ポインタからドラッグ像までの、右下への距離 (論理 px)。
const DRAG_IMAGE_OFFSET: f32 = 8.0;

/// 殻が持つ部品: 描画面、場面、文字の整形、時計。
pub struct Chrome<'w> {
    gfx: Option<Gfx<'w>>,
    /// 直近の表示・リサイズが失敗したか。失敗のログを連続で出さないため。
    gfx_failed: bool,
    /// 直近の画面の構築が失敗したか。同上。
    compose_failed: bool,
    scene: Scene,
    pub(crate) typesetter: Typesetter,
    pub(crate) clock: Clock,
    /// モーション設定。`Ui::motion` と同期し、`Shell::set_motion_preference` で差し替える。
    pub motion: MotionPreference,
}

impl<'w> Chrome<'w> {
    #[must_use]
    pub fn new(fonts: FontSystem) -> Self {
        Self {
            gfx: None,
            gfx_failed: false,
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

    fn open(&mut self, window: &'w Window) {
        // 殻の方針: GPU が使えなくてもアプリは起動し、描画なしで続行する。
        // 失敗はここで 1 回だけ知らせる。`Gfx::open` 自体はエラーを返す。
        match Gfx::open(window) {
            Ok(gfx) => self.gfx = Some(gfx),
            Err(error) => eprintln!("gpu init error: {error}"),
        }
    }

    /// `View::image` が描く画像の作成に使う GPU。GPU が使えなければ `None`。
    #[must_use]
    pub fn gpu(&self) -> Option<(&Device, &Queue)> {
        self.gfx.as_ref().map(Gfx::gpu)
    }

    /// `View::image` が描く画像を差し替える。`None` は透明にする。
    pub fn set_image(&mut self, image: Option<&Texture>) {
        if let Some(gfx) = &mut self.gfx {
            let result = gfx.set_image(image).map(|()| true);
            self.report_gfx(result);
        }
    }

    fn resize(&mut self, size: [u32; 2]) {
        if let Some(gfx) = &mut self.gfx {
            let result = gfx.resize(size).map(|()| true);
            self.report_gfx(result);
        }
    }

    fn present(&mut self, tree: &Tree, size: [u32; 2]) {
        if let Some(gfx) = &mut self.gfx {
            let result = gfx.present(tree, size, &self.scene);
            self.report_gfx(result);
        }
    }

    /// 表示・リサイズの失敗を、成功を挟むまで 1 回だけ知らせる。
    fn report_gfx(&mut self, result: Result<bool, crate::app::GfxError>) {
        match result {
            Ok(_) => self.gfx_failed = false,
            Err(error) => {
                if !self.gfx_failed {
                    eprintln!("gpu present error: {error}");
                }
                self.gfx_failed = true;
            }
        }
    }
}

/// アプリが `Shell::parts` で渡す、1 フレームの部品。殻が、ヘッダ・スクロールする本文・フッタ・
/// メニューの面・ドラッグ像の順に重ねて画面にする。
pub struct Parts {
    pub theme: Theme,
    /// 背景色。
    pub bg: [f32; 4],
    /// 画面の上端に置く。高さは `header_h`。
    pub header: View,
    pub header_h: f32,
    /// ページ全体のスクロール部品の中身。
    pub content: View,
    /// 位置は `footer` 自身が持つ。高さは `footer_h`。
    pub footer: View,
    pub footer_h: f32,
    /// 内部ドラッグ中の荷のラベル。殻が像にして、ポインタの右下の最前面に置く。
    pub drag_label: Option<String>,
}

/// ドラッグ中の荷 `label` の像。`at` はポインタの論理 px の位置。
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

/// 殻が駆動するアプリ。固有部分だけを実装し、`run` へ渡す。
pub trait Shell: Editor + 'static {
    /// アクセシビリティ根のラベル。
    const LABEL: &'static str;

    /// `viewport` (論理 px) の 1 フレームの部品を作る。`Ui::dpi` は設定済み。
    fn parts(&mut self, viewport: [f32; 2]) -> Parts;

    /// フレームの先頭で、前回からの経過を状態へ進める。
    fn tick(&mut self, _lap: Lap) {}

    /// 時間で変わる表示があるか。`true` の間は周期で再描画する。
    fn animating(&self) -> bool {
        false
    }

    /// 現在のモーション設定。既定は環境変数 `CONTIXION_REDUCED_MOTION` 由来。
    fn motion_preference(&self) -> MotionPreference {
        self.ui().motion
    }

    /// モーション設定を差し替える。`Ui` と `Chrome` の両方へ反映する。
    fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.ui_mut().set_motion_preference(preference);
        self.chrome_mut().motion = preference;
    }

    /// 遷移群を `lap` だけ進め、まだ進行中なら真を返す。
    /// `tick` で状態群へ時間を流し、結果を `animating` 判定へ合成する転送ヘルパー。
    fn advance_tweens<T: Lerp>(&mut self, tweens: &mut [Tween<T>], lap: Lap) -> bool {
        advance_tweens(tweens, lap.elapsed)
    }

    /// リストの操作で木が変わったとき、行を表示する前に状態を整える。
    fn reflow(&mut self) {}

    /// `slot` の行を内部ドラッグで運ぶときの荷の種類。運ばない種類は `None`。
    fn row_drag_kind(&self, _slot: Self::Slot) -> Option<u32> {
        None
    }

    /// ポインタが操作帯の内か外かをページへ伝える。
    fn hover_page(&mut self, inside: bool) {
        self.scroll_page(ScrollViewAction::SetHovered(inside));
    }

    /// 入力状態を初期化し、押下の解放で生じた出来事を `apply` へ流す。
    fn reset_and_apply(&mut self, window: &Window) {
        for event in self.reset_input(window) {
            self.apply(window, event);
        }
    }

    /// 帯の外 (ヘッダなど) の押下。受理したら `true`。
    fn press_chrome(&mut self, _window: &Window, _point: [f32; 2]) -> bool {
        false
    }

    /// 副ボタンの押下。アプリが受理したら `true`。既定ではメニューの面を開く。
    fn secondary_pressed(&mut self, _window: &Window, _hit: Hit<Self::Slot>) -> bool {
        false
    }

    /// `Capability::Drag` の部品が、ドラッグで値を変えたかもしれない。
    fn dragged(&mut self, _window: &Window, _hit: Hit<Self::Slot>) {}

    /// 部品の上のホイール。消費したら `true` (既定のスクロールを行わない)。
    fn wheel_widget(&mut self, _hit: Hit<Self::Slot>, _delta: [f32; 2]) -> bool {
        false
    }
    /// 仮想化リストの行を、押した行の上で放した。
    fn row_clicked(&mut self, _window: &Window, _hit: Hit<Self::Slot>) {}
    /// `Capability::Drag` の部品を放した。部品の外で放した場合も呼ぶ。
    fn drag_ended(&mut self, _window: &Window, _hit: Hit<Self::Slot>) {}

    /// ライブラリが状態へ反映しなかった出来事のうち、アプリの状態へ結ぶもの。
    fn apply(&mut self, _window: &Window, _event: PointerEvent<Self::Slot>) {}

    /// 受理されたファイルの落下。
    fn accept_files(&mut self, _paths: &[PathBuf]) {}

    /// `Capability::Canvas` の種類への操作。
    fn canvas(&mut self, _window: &Window, _event: CanvasEvent<Self::Slot>) {}

    /// メニューの面 `slot` の項目が実行された。`path` は外側の階層からの添字の列。
    fn menu_picked(&mut self, _window: &Window, _slot: Self::Slot, _path: &[usize]) {}

    /// キー・文字入力を、フォーカス中の部品より先に受ける。消費したら `true`。
    /// メニューの面が開いている間は呼ばれない。
    fn intercept_key(&mut self, _window: &Window, _input: &Input) -> bool {
        false
    }

    /// フォーカスが `from` から移った後。移った先は `Ui::focus`。
    fn focus_moved(&mut self, _from: Option<Self::Slot>) {}

    /// 現在のポインタの形。入力のたびに反映する。
    fn cursor(&self) -> Cursor {
        Cursor::Default
    }

    /// `Waker::wake` の後。
    fn wake(&mut self, _window: &Window) {}

    /// OS からの終了要求。`false` は閉じずに続行する。
    fn close_requested(&mut self) -> bool {
        true
    }

    /// アプリが終了を決めたか。
    fn finished(&self) -> bool {
        false
    }

    /// 開いておく子ウィンドウ。
    fn windows(&mut self) -> Vec<ChildWindow> {
        Vec::new()
    }

    /// 以後の呼び出しが対象にするウィンドウ。子ウィンドウを持つアプリは、
    /// `ui`・`chrome`・`editing` が `window` の面を指すようにする。
    fn activate(&mut self, _window: WindowKey) {}

    /// 子ウィンドウの終了要求。`windows` から外すと閉じる。
    fn close_window(&mut self, _window: WindowKey) {}

    /// 選んでいるウィンドウが動いた。
    fn moved(&mut self, _window: &Window) {}

    /// 子ウィンドウを破棄する直前。面の状態と描画面を手放す。
    fn window_closed(&mut self, _window: WindowKey) {}

    /// 殻が扱わない入力。
    fn unhandled(&mut self, _window: &Window, _input: &Input) {}
}

/// 部品・メニューの面・画面の構築、配置、スクロール寸法の測定、場面の積み込みを行い、結果を `Ui` へ取り込む。
/// 測定が状態を変えたら、1 回だけ部品から作り直す。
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

/// 1 フレーム: 点滅、時間の進行、構成、欄のスクロール追従、IME 位置、表示。
fn frame<A: Shell>(app: &mut A, window: &Window) {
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
    app.chrome_mut().present(&tree, size);
    app.ui_mut().tree = Some(tree);
}

/// 描画面へ、現在のポインタ位置と修飾キーで `input` を渡す。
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

/// 描画面の押下。外側の面を閉じ、フォーカスを外してから渡す。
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

/// 前回伝えた後にフォーカスが移っていれば、アプリへ伝える。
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
    // 押下した位置へ値が動く部品があるため、移動前にも知らせる。
    if let Some(held) = dragging(app) {
        app.dragged(window, held);
    }
}

/// 行の押下。選択を更新し、木が変わるなら作り直し、運べる種類なら内部ドラッグを始める。
fn press_rows<A: Shell>(app: &mut A, hit: Hit<A::Slot>) {
    if app.click_row(hit) == Followup::Reflow {
        app.reflow();
    }
    if let Some(kind) = app.row_drag_kind(hit.slot) {
        app.begin_row_drag(hit, kind);
    }
}

/// 押下して `Capability::Drag` の部品をつかんでいる対象。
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

fn dispatch<A: Shell>(app: &mut A, window: &Window, input: Input) {
    match input {
        Input::Resized { width, height } => app.chrome_mut().resize([width, height]),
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

fn route<A: Shell>(app: &mut A, window: &Window, input: Input) {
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
        dispatch(app, window, input);
    }
    if let Some((slot, path)) = app.ui_mut().layers.picked.take() {
        app.menu_picked(window, slot, &path);
    }
    notify_focus(app);
}

struct Hosted<A> {
    app: A,
    /// 開いているウィンドウと、最後に設定したポインタの形。
    cursors: HashMap<WindowKey, Cursor>,
}

impl<A: Shell> Hosted<A> {
    /// 選んでいる面の、次の再描画時刻。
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

impl<A: Shell> Handler for Hosted<A> {
    fn ready(&mut self, window: &Window) {
        self.app.activate(window.key());
        self.cursors.insert(window.key(), Cursor::Default);
        self.app.chrome_mut().open(window);
    }

    fn input(&mut self, window: &Window, input: Input) {
        self.app.activate(window.key());
        route(&mut self.app, window, input);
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
        frame(&mut self.app, window);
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

/// `make` が作るアプリをウィンドウで実行する。
///
/// # Errors
///
/// イベントループまたはウィンドウの作成に失敗した場合 `PlatformError` を返す。
pub fn run<A: Shell>(
    config: WindowConfig,
    make: impl FnOnce(Waker) -> A,
) -> Result<(), PlatformError> {
    contixion_platform::run(config, |waker| Hosted {
        app: make(waker),
        cursors: HashMap::new(),
    })
}
