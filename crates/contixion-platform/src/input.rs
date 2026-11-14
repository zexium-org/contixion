//! プラットフォーム非依存の入力型と winit イベントからの変換。

use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    Backspace,
    Delete,
    Enter,
    Escape,
    Tab,
    /// 小文字の文字キー。`Modifiers::command` と組み合わせるショートカット用。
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
    Focus(bool),
    Resized {
        width: u32,
        height: u32,
    },
}

#[must_use]
pub fn modifiers_from(state: ModifiersState) -> Modifiers {
    Modifiers {
        shift: state.shift_key(),
        ctrl: state.control_key(),
        alt: state.alt_key(),
        logo: state.super_key(),
    }
}

#[must_use]
pub fn ime_event(ime: &Ime) -> ImeEvent {
    match ime {
        Ime::Enabled => ImeEvent::Enabled,
        Ime::Preedit(text, cursor) => ImeEvent::Preedit {
            text: text.clone(),
            cursor: *cursor,
        },
        Ime::Commit(text) => ImeEvent::Commit(text.clone()),
        Ime::Disabled => ImeEvent::Disabled,
    }
}

#[must_use]
pub const fn pointer_button(button: MouseButton) -> Option<PointerButton> {
    match button {
        MouseButton::Left => Some(PointerButton::Primary),
        MouseButton::Right => Some(PointerButton::Secondary),
        MouseButton::Middle => Some(PointerButton::Middle),
        _ => None,
    }
}

const fn named_key(key: NamedKey) -> Option<Key> {
    match key {
        NamedKey::ArrowLeft => Some(Key::ArrowLeft),
        NamedKey::ArrowRight => Some(Key::ArrowRight),
        NamedKey::Home => Some(Key::Home),
        NamedKey::End => Some(Key::End),
        NamedKey::Backspace => Some(Key::Backspace),
        NamedKey::Delete => Some(Key::Delete),
        NamedKey::Enter => Some(Key::Enter),
        NamedKey::Escape => Some(Key::Escape),
        NamedKey::Tab => Some(Key::Tab),
        _ => None,
    }
}

/// 押下された 1 キーを入力へ変換する。`text` は修飾キーを除いた入力文字列。
/// 名前付きキーは `Input::Key`。`command` 付きの文字キーは `Input::Key`。
/// それ以外で制御文字を含まない `text` は `Input::Text`。
#[must_use]
pub fn key_input(logical: &WinitKey, text: Option<&str>, modifiers: Modifiers) -> Option<Input> {
    if let WinitKey::Named(named) = logical
        && let Some(key) = named_key(*named)
    {
        return Some(Input::Key { key, modifiers });
    }
    if modifiers.command() {
        let WinitKey::Character(s) = logical else {
            return None;
        };
        let mut chars = s.chars();
        return match (chars.next(), chars.next()) {
            (Some(c), None) => Some(Input::Key {
                key: Key::Character(c.to_ascii_lowercase()),
                modifiers,
            }),
            _ => None,
        };
    }
    text.filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
        .map(|t| Input::Text(t.to_owned()))
}

/// winit のウィンドウイベントを入力へ変換する。`ModifiersChanged` は `modifiers` を更新して `None` を返す。
pub fn from_window_event(event: &WindowEvent, modifiers: &mut Modifiers) -> Option<Input> {
    match event {
        WindowEvent::ModifiersChanged(m) => {
            *modifiers = modifiers_from(m.state());
            None
        }
        WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
            key_input(&event.logical_key, event.text.as_deref(), *modifiers)
        }
        WindowEvent::Ime(ime) => Some(Input::Ime(ime_event(ime))),
        WindowEvent::CursorMoved { position, .. } => Some(Input::PointerMoved {
            x: f64_f32(position.x),
            y: f64_f32(position.y),
        }),
        WindowEvent::MouseInput { state, button, .. } => {
            pointer_button(*button).map(|button| Input::PointerButton {
                button,
                pressed: *state == ElementState::Pressed,
                modifiers: *modifiers,
            })
        }
        WindowEvent::Focused(focused) => Some(Input::Focus(*focused)),
        WindowEvent::Resized(size) => Some(Input::Resized {
            width: size.width,
            height: size.height,
        }),
        _ => None,
    }
}

/// ポインタ座標は画面ピクセルで、絶対値は 2^24 未満。
#[expect(
    clippy::cast_possible_truncation,
    reason = "座標は 2^24 未満で f32 が厳密に表せる"
)]
const fn f64_f32(value: f64) -> f32 {
    value as f32
}

#[cfg(test)]
mod tests {
    use winit::keyboard::SmolStr;

    use super::*;

    const NONE: Modifiers = Modifiers {
        shift: false,
        ctrl: false,
        alt: false,
        logo: false,
    };

    fn character(s: &str) -> WinitKey {
        WinitKey::Character(SmolStr::new(s))
    }

    fn command() -> Modifiers {
        if cfg!(target_os = "macos") {
            Modifiers { logo: true, ..NONE }
        } else {
            Modifiers { ctrl: true, ..NONE }
        }
    }

    #[test]
    fn key_input_table() {
        let shift = Modifiers {
            shift: true,
            ..NONE
        };
        let cases: [(WinitKey, Option<&str>, Modifiers, Option<Input>); 11] = [
            (
                WinitKey::Named(NamedKey::ArrowLeft),
                None,
                shift,
                Some(Input::Key {
                    key: Key::ArrowLeft,
                    modifiers: shift,
                }),
            ),
            (
                WinitKey::Named(NamedKey::Backspace),
                Some("\u{8}"),
                NONE,
                Some(Input::Key {
                    key: Key::Backspace,
                    modifiers: NONE,
                }),
            ),
            (
                WinitKey::Named(NamedKey::Enter),
                Some("\r"),
                NONE,
                Some(Input::Key {
                    key: Key::Enter,
                    modifiers: NONE,
                }),
            ),
            (
                WinitKey::Named(NamedKey::Space),
                Some(" "),
                NONE,
                Some(Input::Text(" ".into())),
            ),
            (WinitKey::Named(NamedKey::F1), None, NONE, None),
            (
                character("a"),
                Some("a"),
                NONE,
                Some(Input::Text("a".into())),
            ),
            (
                character("A"),
                Some("A"),
                shift,
                Some(Input::Text("A".into())),
            ),
            (
                character("a"),
                Some("a"),
                command(),
                Some(Input::Key {
                    key: Key::Character('a'),
                    modifiers: command(),
                }),
            ),
            (
                character("A"),
                Some("A"),
                command(),
                Some(Input::Key {
                    key: Key::Character('a'),
                    modifiers: command(),
                }),
            ),
            (
                character("あ"),
                Some("あ"),
                NONE,
                Some(Input::Text("あ".into())),
            ),
            (character("x"), Some("\u{18}"), NONE, None),
        ];
        for (logical, text, modifiers, expected) in cases {
            assert_eq!(
                key_input(&logical, text, modifiers),
                expected,
                "{logical:?} {text:?} {modifiers:?}"
            );
        }
    }

    #[test]
    fn altgr_is_text_on_non_macos() {
        if cfg!(target_os = "macos") {
            return;
        }
        let altgr = Modifiers {
            ctrl: true,
            alt: true,
            ..NONE
        };
        assert!(!altgr.command());
        assert_eq!(
            key_input(&character("@"), Some("@"), altgr),
            Some(Input::Text("@".into()))
        );
    }

    #[test]
    fn ime_event_table() {
        assert_eq!(ime_event(&Ime::Enabled), ImeEvent::Enabled);
        assert_eq!(
            ime_event(&Ime::Preedit("にほ".into(), Some((3, 6)))),
            ImeEvent::Preedit {
                text: "にほ".into(),
                cursor: Some((3, 6)),
            }
        );
        assert_eq!(
            ime_event(&Ime::Preedit(String::new(), None)),
            ImeEvent::Preedit {
                text: String::new(),
                cursor: None,
            }
        );
        assert_eq!(
            ime_event(&Ime::Commit("日本".into())),
            ImeEvent::Commit("日本".into())
        );
        assert_eq!(ime_event(&Ime::Disabled), ImeEvent::Disabled);
    }

    #[test]
    fn pointer_button_table() {
        assert_eq!(
            pointer_button(MouseButton::Left),
            Some(PointerButton::Primary)
        );
        assert_eq!(
            pointer_button(MouseButton::Right),
            Some(PointerButton::Secondary)
        );
        assert_eq!(
            pointer_button(MouseButton::Middle),
            Some(PointerButton::Middle)
        );
        assert_eq!(pointer_button(MouseButton::Back), None);
    }

    #[test]
    fn modifiers_from_state() {
        let state = ModifiersState::SHIFT | ModifiersState::SUPER;
        assert_eq!(
            modifiers_from(state),
            Modifiers {
                shift: true,
                logo: true,
                ..NONE
            }
        );
    }

    #[test]
    fn window_event_table() {
        let mut modifiers = NONE;
        assert_eq!(
            from_window_event(&WindowEvent::Focused(true), &mut modifiers),
            Some(Input::Focus(true))
        );
        assert_eq!(
            from_window_event(
                &WindowEvent::Resized(winit::dpi::PhysicalSize::new(640, 480)),
                &mut modifiers
            ),
            Some(Input::Resized {
                width: 640,
                height: 480,
            })
        );
        assert_eq!(
            from_window_event(&WindowEvent::Ime(Ime::Commit("a".into())), &mut modifiers),
            Some(Input::Ime(ImeEvent::Commit("a".into())))
        );
        assert_eq!(
            from_window_event(&WindowEvent::Occluded(true), &mut modifiers),
            None
        );
    }
}
