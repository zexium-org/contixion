//! contixion-platform: ウィンドウ・入力・IME・AccessKit。
//!
//! - `input`: プラットフォーム非依存の入力型と winit からの変換。
//! - `clipboard`: コピー・切り取り・貼り付け。`blink`: カーソルの点滅。
//! - `text_input`: 1 行テキスト入力の Reducer (書記素単位の編集、IME のプリエディット)。
//! - `accessibility`: `TextInputState` から AccessKit のツリーを生成。
//! - `window`: winit のイベントループ、AccessKit アダプタ、`Store` の起床通知。

pub use accesskit;

pub mod accessibility;
pub mod blink;
pub mod clipboard;
pub mod input;
pub mod text_input;
pub mod window;

pub use clipboard::{
    ClipboardBackend, ClipboardCommand, SystemClipboard, clipboard_command, run_command,
};
pub use input::{ImeEvent, Input, Key, Modifiers, PointerButton};
pub use text_input::{
    Composition, Preedit, TextInput, TextInputAction, TextInputState, action_for,
};
pub use window::{Handler, PlatformError, Waker, Window, WindowConfig, run};
