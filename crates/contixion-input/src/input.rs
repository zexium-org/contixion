//! プラットフォーム非依存の入力型。

use std::path::PathBuf;

#[expect(
    clippy::struct_excessive_bools,
    reason = "4 つの修飾キーは独立した押下状態"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub logo: bool,
}

impl Modifiers {
    /// ショートカットの修飾キー。macOS は Command、他は Ctrl。
    /// `AltGr` は Ctrl + Alt として届くため、Alt を伴う Ctrl は含めない。
    #[must_use]
    pub const fn command(self) -> bool {
        if cfg!(target_os = "macos") {
            self.logo
        } else {
            self.ctrl && !self.alt
        }
    }

    /// Alt 単独のショートカット。macOS の Option は文字入力に使うため、常に偽。
    #[must_use]
    pub const fn alternate(self) -> bool {
        !cfg!(target_os = "macos") && self.alt && !self.ctrl && !self.logo
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    PageUp,
    PageDown,
    Home,
    End,
    Backspace,
    Delete,
    Enter,
    Escape,
    Tab,
    /// ファンクションキー。値は 1〜12。
    F(u8),
    /// 小文字の文字キー。`Modifiers::command` か Alt と組み合わせるショートカット用。
    Character(char),
}

/// winit の `Ime` と同じ 4 種。`Preedit::cursor` は文字列内のバイト範囲。`None` はカーソル非表示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImeEvent {
    Enabled,
    Preedit {
        text: String,
        cursor: Option<(usize, usize)>,
    },
    Commit(String),
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Key {
        key: Key,
        modifiers: Modifiers,
    },
    /// 制御文字を含まない入力文字列。
    Text(String),
    Ime(ImeEvent),
    /// ウィンドウ内の物理 px。
    PointerMoved {
        x: f32,
        y: f32,
    },
    PointerButton {
        button: PointerButton,
        pressed: bool,
        modifiers: Modifiers,
    },
    /// ホイールとタッチパッドの移動量 (論理 px)。正の値は内容を右・下へ動かす (winit と同じ符号)。
    Wheel {
        dx: f32,
        dy: f32,
        modifiers: Modifiers,
    },
    Focus(bool),
    /// 修飾キーの押下状態が変わった。
    Modifiers(Modifiers),
    /// OS のファイルがウィンドウの上へ入った。winit は 1 ファイルにつき 1 回届けるため、変換は `paths` を 1 件にする。
    FileHovered {
        paths: Vec<PathBuf>,
    },
    /// OS のファイルが落とされた。1 回の落下は、ファイルごとに 1 回届く。
    FileDropped {
        paths: Vec<PathBuf>,
    },
    FileHoverCancelled,
    Resized {
        width: u32,
        height: u32,
    },
}
