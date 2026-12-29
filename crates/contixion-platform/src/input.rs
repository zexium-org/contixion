//! winit イベントから `contixion_input::Input` への変換。

use contixion_input::{ImeEvent, Input, Key, Modifiers, PointerButton};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};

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

/// `MouseScrollDelta::LineDelta` の 1 行あたりの px。
pub const WHEEL_LINE_PX: f32 = 40.0;

/// ホイールの移動量を [dx, dy] へ変換する。`LineDelta` は `WHEEL_LINE_PX` 倍、`PixelDelta` は値をそのまま使う。
#[must_use]
pub fn wheel_delta(delta: &MouseScrollDelta) -> [f32; 2] {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => [x * WHEEL_LINE_PX, y * WHEEL_LINE_PX],
        MouseScrollDelta::PixelDelta(p) => [f64_f32(p.x), f64_f32(p.y)],
    }
}

const fn named_key(key: NamedKey) -> Option<Key> {
    match key {
        NamedKey::ArrowLeft => Some(Key::ArrowLeft),
        NamedKey::ArrowRight => Some(Key::ArrowRight),
        NamedKey::ArrowUp => Some(Key::ArrowUp),
        NamedKey::ArrowDown => Some(Key::ArrowDown),
        NamedKey::PageUp => Some(Key::PageUp),
        NamedKey::PageDown => Some(Key::PageDown),
        NamedKey::Home => Some(Key::Home),
        NamedKey::End => Some(Key::End),
        NamedKey::Backspace => Some(Key::Backspace),
        NamedKey::Delete => Some(Key::Delete),
        NamedKey::Enter => Some(Key::Enter),
        NamedKey::Escape => Some(Key::Escape),
        NamedKey::Tab => Some(Key::Tab),
        NamedKey::F1 => Some(Key::F(1)),
        NamedKey::F2 => Some(Key::F(2)),
        NamedKey::F3 => Some(Key::F(3)),
        NamedKey::F4 => Some(Key::F(4)),
        NamedKey::F5 => Some(Key::F(5)),
        NamedKey::F6 => Some(Key::F(6)),
        NamedKey::F7 => Some(Key::F(7)),
        NamedKey::F8 => Some(Key::F(8)),
        NamedKey::F9 => Some(Key::F(9)),
        NamedKey::F10 => Some(Key::F(10)),
        NamedKey::F11 => Some(Key::F(11)),
        NamedKey::F12 => Some(Key::F(12)),
        _ => None,
    }
}

/// 押下された 1 キーを入力へ変換する。`text` は修飾キーを除いた入力文字列。
/// 名前付きキーは `Input::Key`。`command` か Alt 付きの文字キーは `Input::Key`。
/// それ以外で制御文字を含まない `text` は `Input::Text`。
#[must_use]
pub fn key_input(logical: &WinitKey, text: Option<&str>, modifiers: Modifiers) -> Option<Input> {
    if let WinitKey::Named(named) = logical
        && let Some(key) = named_key(*named)
    {
        return Some(Input::Key { key, modifiers });
    }
    if modifiers.command() || modifiers.alternate() {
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

/// winit のウィンドウイベントを入力へ変換する。`ModifiersChanged` は `modifiers` も更新する。
pub fn from_window_event(event: &WindowEvent, modifiers: &mut Modifiers) -> Option<Input> {
    match event {
        WindowEvent::ModifiersChanged(m) => {
            *modifiers = modifiers_from(m.state());
            Some(Input::Modifiers(*modifiers))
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
        WindowEvent::MouseWheel { delta, .. } => {
            let [dx, dy] = wheel_delta(delta);
            Some(Input::Wheel {
                dx,
                dy,
                modifiers: *modifiers,
            })
        }
        WindowEvent::Focused(focused) => Some(Input::Focus(*focused)),
        WindowEvent::HoveredFile(path) => Some(Input::FileHovered {
            paths: vec![path.clone()],
        }),
        WindowEvent::DroppedFile(path) => Some(Input::FileDropped {
            paths: vec![path.clone()],
        }),
        WindowEvent::HoveredFileCancelled => Some(Input::FileHoverCancelled),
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
    use winit::dpi::PhysicalPosition;
    use winit::event::{DeviceId, TouchPhase};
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
            (
                WinitKey::Named(NamedKey::F1),
                None,
                NONE,
                Some(Input::Key {
                    key: Key::F(1),
                    modifiers: NONE,
                }),
            ),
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
    fn navigation_key_table() {
        let shift = Modifiers {
            shift: true,
            ..NONE
        };
        let cases = [
            (NamedKey::ArrowUp, Key::ArrowUp),
            (NamedKey::ArrowDown, Key::ArrowDown),
            (NamedKey::PageUp, Key::PageUp),
            (NamedKey::PageDown, Key::PageDown),
        ];
        for (named, key) in cases {
            for modifiers in [NONE, shift] {
                assert_eq!(
                    key_input(&WinitKey::Named(named), None, modifiers),
                    Some(Input::Key { key, modifiers }),
                    "{named:?} {modifiers:?}"
                );
            }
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
    fn alt_character_is_a_shortcut_on_non_macos() {
        let alt = Modifiers { alt: true, ..NONE };
        let expected = if cfg!(target_os = "macos") {
            Input::Text("s".into())
        } else {
            Input::Key {
                key: Key::Character('s'),
                modifiers: alt,
            }
        };
        assert_eq!(key_input(&character("s"), Some("s"), alt), Some(expected));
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
    fn wheel_delta_table() {
        let cases = [
            (MouseScrollDelta::LineDelta(0.0, 0.0), [0.0, 0.0]),
            (MouseScrollDelta::LineDelta(0.0, 1.0), [0.0, 40.0]),
            (MouseScrollDelta::LineDelta(-1.0, 2.5), [-40.0, 100.0]),
            (
                MouseScrollDelta::PixelDelta(PhysicalPosition::new(12.5, -3.0)),
                [12.5, -3.0],
            ),
            (
                MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, 0.0)),
                [0.0, 0.0],
            ),
        ];
        for (delta, expected) in cases {
            let actual = wheel_delta(&delta);
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(left, right)| (left - right).abs() < f32::EPSILON),
                "{delta:?}: {actual:?} != {expected:?}"
            );
        }
    }

    #[test]
    fn wheel_event_carries_modifiers() {
        let shift = Modifiers {
            shift: true,
            ..NONE
        };
        let ctrl = Modifiers { ctrl: true, ..NONE };
        let event = WindowEvent::MouseWheel {
            device_id: DeviceId::dummy(),
            delta: MouseScrollDelta::LineDelta(0.0, -1.0),
            phase: TouchPhase::Moved,
        };
        for modifiers in [NONE, shift, ctrl] {
            let mut state = modifiers;
            assert_eq!(
                from_window_event(&event, &mut state),
                Some(Input::Wheel {
                    dx: 0.0,
                    dy: -40.0,
                    modifiers,
                })
            );
        }
    }

    #[test]
    fn file_event_table() {
        let path = || std::path::PathBuf::from("a.png");
        let mut modifiers = NONE;
        let cases = [
            (
                WindowEvent::HoveredFile(path()),
                Input::FileHovered {
                    paths: vec![path()],
                },
            ),
            (
                WindowEvent::DroppedFile(path()),
                Input::FileDropped {
                    paths: vec![path()],
                },
            ),
            (WindowEvent::HoveredFileCancelled, Input::FileHoverCancelled),
        ];
        for (event, expected) in cases {
            assert_eq!(
                from_window_event(&event, &mut modifiers),
                Some(expected),
                "{event:?}"
            );
        }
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
