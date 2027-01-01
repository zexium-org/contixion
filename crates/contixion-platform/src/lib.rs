#![allow(
    clippy::multiple_crate_versions,
    reason = "duplicate versions come from upstream dependencies (winit, ngpu, fontique, ...) and cannot be fixed here"
)]

pub use accesskit;

pub mod accessibility;
pub mod blink;
pub mod clipboard;
mod input;
mod owner;
pub mod window;

pub use clipboard::{
    ClipboardBackend, ClipboardCommand, ClipboardError, SystemClipboard, clipboard_command,
    run_command,
};
pub use contixion_input::{
    Composition, ImeEvent, Input, Key, Modifiers, PointerButton, Preedit, TextInput,
    TextInputAction, TextInputState, action_for, goal_from_px, px_from_goal,
};
pub use window::{
    ChildWindow, Cursor, Handler, PlatformError, Waker, Window, WindowConfig, WindowKey, run,
};
