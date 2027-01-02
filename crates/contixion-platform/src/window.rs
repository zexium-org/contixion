use std::collections::HashMap;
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
use crate::owner;

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("event loop: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),
    #[error("window: {0}")]
    Window(#[from] winit::error::OsError),
}

pub struct WindowConfig {
    pub title: String,
    pub size: [u32; 2],
    /// Top-left of the outer frame in physical px; ignored where positioning is unsupported.
    pub position: Option<[i32; 2]>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowKey(pub u64);

impl WindowKey {
    pub const MAIN: Self = Self(0);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildWindow {
    pub key: WindowKey,
    pub title: String,
    pub size: [u32; 2],
    /// Blocks input to other windows while open.
    pub modal: bool,
    /// `false` creates an independent window.
    pub owned: bool,
    pub position: Option<[i32; 2]>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Default,
    Pointer,
    Grab,
    Grabbing,
    ResizeHorizontal,
    ResizeVertical,
    Text,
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

#[derive(Clone)]
pub struct Window {
    inner: Arc<winit::window::Window>,
    key: WindowKey,
}

impl Window {
    #[must_use]
    pub fn key(&self) -> WindowKey {
        self.key
    }

    #[must_use]
    pub fn size(&self) -> [u32; 2] {
        let size = self.inner.inner_size();
        [size.width, size.height]
    }

    #[must_use]
    pub fn scale_factor(&self) -> f64 {
        self.inner.scale_factor()
    }

    /// `None` where unavailable (Wayland).
    #[must_use]
    pub fn position(&self) -> Option<[i32; 2]> {
        let position = self.inner.outer_position().ok()?;
        Some([position.x, position.y])
    }

    pub fn request_redraw(&self) {
        self.inner.request_redraw();
    }

    pub fn set_title(&self, title: &str) {
        self.inner.set_title(title);
    }

    pub fn set_cursor(&self, cursor: Cursor) {
        self.inner.set_cursor(CursorIcon::from(cursor));
    }

    pub fn set_ime_allowed(&self, allowed: bool) {
        self.inner.set_ime_allowed(allowed);
    }

    pub fn set_ime_cursor_area(&self, rect: [f32; 4]) {
        self.inner.set_ime_cursor_area(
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
        self.inner.window_handle()
    }
}

impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.inner.display_handle()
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

#[derive(Clone)]
pub struct Waker(EventLoopProxy<UserEvent>);

impl Waker {
    pub fn wake(&self) {
        let _ = self.0.send_event(UserEvent::Wake);
    }

    #[must_use]
    pub fn into_fn(self) -> Arc<dyn Fn() + Send + Sync> {
        Arc::new(move || self.wake())
    }
}

/// The first call for each window is `ready`. No `'static` bound: a handler may own values
/// branded by a scoped lifetime (e.g. a GPU device brand), as long as it outlives `run`.
pub trait Handler {
    fn ready(&mut self, window: &Window);
    fn input(&mut self, window: &Window, input: Input);
    fn wake(&mut self, window: &Window);
    fn redraw(&mut self, window: &Window);
    fn accessibility_tree(&mut self) -> TreeUpdate;
    fn access_action(&mut self, window: &Window, request: ActionRequest);
    /// `None` redraws only on input and wake.
    fn deadline(&mut self) -> Option<Instant> {
        None
    }
    /// Read after each event; differences are opened or closed.
    fn children(&mut self) -> Vec<ChildWindow> {
        Vec::new()
    }
    fn moved(&mut self, _window: &Window) {}
    /// Release the window's surface here.
    fn closed(&mut self, _window: &Window) {}
    /// The main window stays open on `false`. Child windows stay open until removed from
    /// `children`.
    fn close_requested(&mut self, _window: &Window) -> bool {
        true
    }
    fn finished(&self) -> bool {
        false
    }
}

struct Running {
    window: Window,
    adapter: accesskit_winit::Adapter,
    child: Option<ChildWindow>,
}

struct App<H> {
    config: WindowConfig,
    proxy: EventLoopProxy<UserEvent>,
    // Drop `handler`, which owns surfaces, before the window.
    handler: H,
    modifiers: Modifiers,
    windows: HashMap<WindowId, Running>,
    error: Option<PlatformError>,
}

impl<H: Handler> App<H> {
    fn open(
        &mut self,
        event_loop: &ActiveEventLoop,
        child: Option<ChildWindow>,
    ) -> Result<(), PlatformError> {
        let (key, title, size, position) = match &child {
            Some(child) => (child.key, child.title.clone(), child.size, child.position),
            None => (
                WindowKey::MAIN,
                self.config.title.clone(),
                self.config.size,
                self.config.position,
            ),
        };
        let mut attributes = WindowAttributes::default()
            .with_title(title)
            .with_inner_size(LogicalSize::new(size[0], size[1]))
            .with_visible(false);
        if let Some([x, y]) = position {
            attributes = attributes.with_position(PhysicalPosition::new(x, y));
        }
        let parent = child
            .as_ref()
            .filter(|child| child.owned)
            .and_then(|_| self.find(WindowKey::MAIN))
            .map(|running| Arc::clone(&running.window.inner));
        if let Some(parent) = &parent {
            attributes = owner::attributes(attributes, parent);
        }
        let inner = Arc::new(event_loop.create_window(attributes)?);
        if let Some(parent) = &parent {
            owner::adopt(&inner, parent);
        }
        let adapter =
            accesskit_winit::Adapter::with_event_loop_proxy(event_loop, &inner, self.proxy.clone());
        inner.set_visible(true);
        if child.is_some() {
            inner.focus_window();
        }
        let id = inner.id();
        let window = Window { inner, key };
        self.handler.ready(&window);
        window.request_redraw();
        self.windows.insert(
            id,
            Running {
                window,
                adapter,
                child,
            },
        );
        Ok(())
    }

    fn find(&self, key: WindowKey) -> Option<&Running> {
        self.windows
            .values()
            .find(|running| running.window.key == key)
    }

    fn reconcile(&mut self, event_loop: &ActiveEventLoop) -> Result<(), PlatformError> {
        if self.windows.is_empty() {
            return Ok(());
        }
        let wanted = self.handler.children();
        let stale: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, running)| {
                running.child.is_some()
                    && !wanted.iter().any(|child| child.key == running.window.key)
            })
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            if let Some(running) = self.windows.remove(&id) {
                self.handler.closed(&running.window);
                self.redraw_all();
            }
        }
        for child in wanted {
            let open = self
                .windows
                .values_mut()
                .find(|running| running.window.key == child.key);
            match open {
                Some(running) => {
                    if running
                        .child
                        .as_ref()
                        .is_some_and(|old| old.title != child.title)
                    {
                        running.window.set_title(&child.title);
                    }
                    running.child = Some(child);
                }
                None => self.open(event_loop, Some(child))?,
            }
        }
        Ok(())
    }

    fn blocked(&self, key: WindowKey) -> bool {
        let mut modal = self
            .windows
            .values()
            .filter(|running| running.child.as_ref().is_some_and(|child| child.modal))
            .peekable();
        modal.peek().is_some() && !modal.any(|running| running.window.key == key)
    }

    fn redraw_all(&self) {
        for running in self.windows.values() {
            running.window.request_redraw();
        }
    }
}

/// Release and move pass so that a started operation can finish.
fn starts_operation(event: &WindowEvent) -> bool {
    match event {
        WindowEvent::MouseInput { state, .. } => state.is_pressed(),
        WindowEvent::KeyboardInput { event, .. } => event.state.is_pressed(),
        WindowEvent::MouseWheel { .. }
        | WindowEvent::Ime(_)
        | WindowEvent::DroppedFile(_)
        | WindowEvent::HoveredFile(_) => true,
        _ => false,
    }
}

impl<H: Handler> ApplicationHandler<UserEvent> for App<H> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.windows.is_empty() {
            return;
        }
        if let Err(error) = self.open(event_loop, None) {
            self.error = Some(error);
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(key) = self.windows.get(&id).map(|running| running.window.key) else {
            return;
        };
        let blocked = self.blocked(key);
        let Some(running) = self.windows.get_mut(&id) else {
            return;
        };
        running.adapter.process_event(&running.window.inner, &event);
        match &event {
            WindowEvent::CloseRequested => {
                let accepted = self.handler.close_requested(&running.window);
                if accepted && running.child.is_none() {
                    event_loop.exit();
                } else {
                    self.redraw_all();
                }
            }
            WindowEvent::Moved(_) => self.handler.moved(&running.window),
            WindowEvent::RedrawRequested => {
                self.handler.redraw(&running.window);
                running
                    .adapter
                    .update_if_active(|| self.handler.accessibility_tree());
            }
            _ => {
                if blocked && starts_operation(&event) {
                    return;
                }
                if let Some(input) = from_window_event(&event, &mut self.modifiers) {
                    let resized = matches!(input, Input::Resized { .. });
                    self.handler.input(&running.window, input);
                    if resized {
                        running.window.request_redraw();
                    } else {
                        self.redraw_all();
                    }
                }
            }
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::ResumeTimeReached { .. } = cause {
            self.redraw_all();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.handler.finished() {
            return event_loop.exit();
        }
        if let Err(error) = self.reconcile(event_loop) {
            self.error = Some(error);
            return event_loop.exit();
        }
        event_loop.set_control_flow(
            self.handler
                .deadline()
                .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
        );
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Wake => {
                let Some(id) = self
                    .windows
                    .iter()
                    .find(|(_, running)| running.child.is_none())
                    .map(|(id, _)| *id)
                else {
                    return;
                };
                if let Some(running) = self.windows.get(&id) {
                    self.handler.wake(&running.window);
                }
                self.redraw_all();
            }
            UserEvent::Access(event) => {
                let Some(running) = self.windows.get_mut(&event.window_id) else {
                    return;
                };
                match event.window_event {
                    accesskit_winit::WindowEvent::InitialTreeRequested => running
                        .adapter
                        .update_if_active(|| self.handler.accessibility_tree()),
                    accesskit_winit::WindowEvent::ActionRequested(request) => {
                        self.handler.access_action(&running.window, request);
                        running.window.request_redraw();
                    }
                    accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
                }
            }
        }
    }
}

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
        windows: HashMap::new(),
        error: None,
    };
    event_loop.run_app(&mut app)?;
    match app.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}
