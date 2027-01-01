use std::path::PathBuf;

#[expect(
    clippy::struct_excessive_bools,
    reason = "the four modifier keys are independent states"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub logo: bool,
}

impl Modifiers {
    /// Command on macOS, Ctrl elsewhere. Ctrl with Alt is excluded because AltGr arrives that way.
    #[must_use]
    pub const fn command(self) -> bool {
        if cfg!(target_os = "macos") {
            self.logo
        } else {
            self.ctrl && !self.alt
        }
    }

    /// Always false on macOS, where Option types characters.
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
    F(u8),
    Character(char),
}

/// `Preedit::cursor` is a byte range; `None` hides the cursor.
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
    Text(String),
    Ime(ImeEvent),
    /// Physical px within the window.
    PointerMoved {
        x: f32,
        y: f32,
    },
    PointerButton {
        button: PointerButton,
        pressed: bool,
        modifiers: Modifiers,
    },
    /// Logical px; positive moves content right / down (same sign as winit).
    Wheel {
        dx: f32,
        dy: f32,
        modifiers: Modifiers,
    },
    Focus(bool),
    Modifiers(Modifiers),
    /// winit reports one event per file, so `paths` has one entry.
    FileHovered {
        paths: Vec<PathBuf>,
    },
    /// Delivered once per dropped file.
    FileDropped {
        paths: Vec<PathBuf>,
    },
    FileHoverCancelled,
    Resized {
        width: u32,
        height: u32,
    },
}
