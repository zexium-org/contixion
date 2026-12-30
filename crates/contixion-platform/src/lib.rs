//! contixion-platform: ウィンドウ・入力・IME・AccessKit。
//!
//! - `input`: winit のイベントから `Input` への変換。入力型と `TextInput` は `contixion-input` が定義する。
//! - `clipboard`: コピー・切り取り・貼り付け。`blink`: カーソルの点滅。
//! - `accessibility`: `TextInputState` から AccessKit のツリーを生成。
//! - `window`: winit のイベントループ、AccessKit アダプタ、`Store` の起床通知。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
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
