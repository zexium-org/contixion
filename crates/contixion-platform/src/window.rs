//! winit のイベントループ、AccessKit アダプタ、UI スレッドの起床通知。

use std::sync::Arc;

use accesskit::{ActionRequest, TreeUpdate};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};

use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{CursorIcon, WindowAttributes, WindowId};

use contixion_input::{Input, Modifiers};

use crate::input::from_window_event;

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("event loop: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),
    #[error("window: {0}")]
    Window(#[from] winit::error::OsError),
}

pub struct WindowConfig {
    pub title: String,
    /// 論理 px。
    pub size: [u32; 2],
}

/// ポインタの形。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Default,
    /// 押せる対象。
    Pointer,
    /// 掴んで動かせる対象。
    Grab,
    /// 掴んで動かしている間。
    Grabbing,
    /// 左右の寸法変更。
    ResizeHorizontal,
    /// 上下の寸法変更。
    ResizeVertical,
    /// 文字の選択。
    Text,
    /// 操作できない対象。
    NotAllowed,
}

impl From<Cursor> for CursorIcon {
    fn from(cursor: Cursor) -> Self {
        match cursor {
            Cursor::Default => Self::Default,
            Cursor::Pointer => Self::Pointer,
            Cursor::Grab => Self::Grab,
            Cursor::Grabbing => Self::Grabbing,
            Cursor::ResizeHorizontal => Self::EwResize,
            Cursor::ResizeVertical => Self::NsResize,
            Cursor::Text => Self::Text,
            Cursor::NotAllowed => Self::NotAllowed,
        }
    }
}

/// ウィンドウへの共有参照。raw-window-handle としてそのまま渡せる。
#[derive(Clone)]
pub struct Window(Arc<winit::window::Window>);

impl Window {
    /// 内側の物理 px。
    #[must_use]
    pub fn size(&self) -> [u32; 2] {
        let size = self.0.inner_size();
        [size.width, size.height]
    }

    #[must_use]
    pub fn scale_factor(&self) -> f64 {
        self.0.scale_factor()
    }

    pub fn request_redraw(&self) {
        self.0.request_redraw();
    }

    pub fn set_title(&self, title: &str) {
        self.0.set_title(title);
    }

    pub fn set_cursor(&self, cursor: Cursor) {
        self.0.set_cursor(CursorIcon::from(cursor));
    }

    pub fn set_ime_allowed(&self, allowed: bool) {
        self.0.set_ime_allowed(allowed);
    }

    /// IME の候補ウィンドウの基準にするカーソル矩形 [x0, y0, x1, y1] (物理 px、ウィンドウ内)。
    pub fn set_ime_cursor_area(&self, rect: [f32; 4]) {
        self.0.set_ime_cursor_area(
            PhysicalPosition::new(f64::from(rect[0]), f64::from(rect[1])),
            PhysicalSize::new(
                f64::from((rect[2] - rect[0]).max(1.0)),
                f64::from((rect[3] - rect[1]).max(1.0)),
            ),
        );
    }
}

impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.0.display_handle()
    }
}

enum UserEvent {
    Wake,
    Access(accesskit_winit::Event),
}

impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Access(event)
    }
}

/// 任意のスレッドから UI スレッドを起こす。起床後に `Handler::wake` が呼ばれる。
#[derive(Clone)]
pub struct Waker(EventLoopProxy<UserEvent>);

impl Waker {
    pub fn wake(&self) {
        let _ = self.0.send_event(UserEvent::Wake);
    }

    /// `Store::with_waker` へ渡す形式。
    #[must_use]
    pub fn into_fn(self) -> Arc<dyn Fn() + Send + Sync> {
        Arc::new(move || self.wake())
    }
}

/// UI スレッドで呼ばれるコールバック。ウィンドウ作成後の `ready` が最初。
pub trait Handler: 'static {
    fn ready(&mut self, window: &Window);
    fn input(&mut self, window: &Window, input: Input);
    /// `Waker::wake` の後。`Store::drain` を呼ぶ。
    fn wake(&mut self, window: &Window);
    /// 描画要求。1 フレームごとに 1 回。
    fn redraw(&mut self, window: &Window);
    fn accessibility_tree(&mut self) -> TreeUpdate;
    fn access_action(&mut self, window: &Window, request: ActionRequest);
    /// 次に `redraw` を要求する時刻。`None` は入力と起床だけで再描画する。
    fn deadline(&mut self) -> Option<Instant> {
        None
    }
    /// OS からの終了要求。`false` は閉じずに続行する。
    fn close_requested(&mut self, _window: &Window) -> bool {
        true
    }
    /// アプリが終了を決めたか。`true` になった時点でイベントループを終える。
    fn finished(&self) -> bool {
        false
    }
}

struct Running {
    window: Window,
    adapter: accesskit_winit::Adapter,
}

struct App<H> {
    config: WindowConfig,
    proxy: EventLoopProxy<UserEvent>,
    handler: H,
    modifiers: Modifiers,
    running: Option<Running>,
    /// `resumed` 内で起きた失敗。イベントループ終了後に `run` が返す。
    error: Option<PlatformError>,
}

impl<H: Handler> ApplicationHandler<UserEvent> for App<H> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.running.is_some() {
            return;
        }
        let attributes = WindowAttributes::default()
            .with_title(self.config.title.clone())
            .with_inner_size(LogicalSize::new(self.config.size[0], self.config.size[1]))
            .with_visible(false);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.error = Some(PlatformError::from(error));
                return event_loop.exit();
            }
        };
        let adapter = accesskit_winit::Adapter::with_event_loop_proxy(
            event_loop,
            &window,
            self.proxy.clone(),
        );
        window.set_visible(true);
        let window = Window(window);
        self.handler.ready(&window);
        window.request_redraw();
        self.running = Some(Running { window, adapter });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(running) = &mut self.running else {
            return;
        };
        running.adapter.process_event(&running.window.0, &event);
        match &event {
            WindowEvent::CloseRequested => {
                if self.handler.close_requested(&running.window) {
                    event_loop.exit();
                } else {
                    running.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                self.handler.redraw(&running.window);
                running
                    .adapter
                    .update_if_active(|| self.handler.accessibility_tree());
            }
            _ => {
                if let Some(input) = from_window_event(&event, &mut self.modifiers) {
                    self.handler.input(&running.window, input);
                    running.window.request_redraw();
                }
            }
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::ResumeTimeReached { .. } = cause
            && let Some(running) = &self.running
        {
            running.window.request_redraw();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.handler.finished() {
            return event_loop.exit();
        }
        event_loop.set_control_flow(
            self.handler
                .deadline()
                .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
        );
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: UserEvent) {
        let Some(running) = &mut self.running else {
            return;
        };
        match event {
            UserEvent::Wake => {
                self.handler.wake(&running.window);
                running.window.request_redraw();
            }
            UserEvent::Access(event) => match event.window_event {
                accesskit_winit::WindowEvent::InitialTreeRequested => running
                    .adapter
                    .update_if_active(|| self.handler.accessibility_tree()),
                accesskit_winit::WindowEvent::ActionRequested(request) => {
                    self.handler.access_action(&running.window, request);
                    running.window.request_redraw();
                }
                accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
            },
        }
    }
}

/// ウィンドウを作成してイベントループを実行する。`make` はウィンドウ作成前に 1 回呼ばれる。
///
/// # Errors
///
/// イベントループまたはウィンドウの作成に失敗した場合 `PlatformError` を返す。
pub fn run<H: Handler>(
    config: WindowConfig,
    make: impl FnOnce(Waker) -> H,
) -> Result<(), PlatformError> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    let handler = make(Waker(proxy.clone()));
    let mut app = App {
        config,
        proxy,
        handler,
        modifiers: Modifiers::default(),
        running: None,
        error: None,
    };
    event_loop.run_app(&mut app)?;
    match app.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}
