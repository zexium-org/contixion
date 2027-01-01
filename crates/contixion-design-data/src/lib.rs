//! Spectrum Design Data (SDD) tokens, resolved by `build.rs` into static per-mode-context values.

mod generated {
    use crate::TokenValue;

    include!(concat!(env!("OUT_DIR"), "/design_data.rs"));
}

pub mod components {
    use crate::{OptionError, StateKind, StateTrigger};

    pub use contixion_icons::IconName;

    include!(concat!(env!("OUT_DIR"), "/components.rs"));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptionError {
    pub component: &'static str,
    pub description: &'static str,
}

impl std::fmt::Display for OptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.component, self.description)
    }
}

impl std::error::Error for OptionError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateTrigger {
    Prop,
    Interaction,
}

pub trait StateKind: Copy {
    fn name(self) -> &'static str;
    fn trigger(self) -> Option<StateTrigger>;
    fn precedence(self) -> u32;
}

/// Resolution steps 1-2: drop all interaction states while `disabled` is active.
#[must_use]
pub fn effective_states<S: StateKind>(active: &[S]) -> Vec<S> {
    let disabled = active.iter().any(|state| state.name() == "disabled");
    active
        .iter()
        .copied()
        .filter(|state| !(disabled && state.trigger() == Some(StateTrigger::Interaction)))
        .collect()
}

#[must_use]
pub fn interaction_precedences<S: StateKind>(matched: &[S]) -> Vec<u32> {
    let mut values: Vec<u32> = matched
        .iter()
        .copied()
        .filter(|state| state.trigger() == Some(StateTrigger::Interaction))
        .map(S::precedence)
        .collect();
    values.sort_unstable_by(|a, b| b.cmp(a));
    values
}

/// Step 5: the first difference decides; if one is a prefix of the other, the longer wins.
#[must_use]
pub fn compare_precedences(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    a.iter()
        .zip(b)
        .map(|(x, y)| x.cmp(y))
        .find(|order| order.is_ne())
        .unwrap_or_else(|| a.len().cmp(&b.len()))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenValue {
    Color(u8, u8, u8, u8),
    Length(f32),
    Number(f32),
    Text(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorScheme {
    Light,
    Dark,
    Wireframe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scale {
    Desktop,
    Mobile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Contrast {
    Regular,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModeContext {
    pub color_scheme: ColorScheme,
    pub scale: Scale,
    pub contrast: Contrast,
}

impl ModeContext {
    const SCALES: usize = 2;
    const CONTRASTS: usize = 2;
    pub const COUNT: usize = 3 * Self::SCALES * Self::CONTRASTS;

    const fn index(self) -> usize {
        (self.color_scheme as usize * Self::SCALES + self.scale as usize) * Self::CONTRASTS
            + self.contrast as usize
    }
}

const _: () = assert!(ModeContext::COUNT == generated::CONTEXT_COUNT);

/// Rows (one per mode) sharing a conceptId or `legacyKey` form one identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TokenId(u32);

impl TokenId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[must_use]
pub const fn token_count() -> usize {
    generated::TOKEN_COUNT
}

pub fn all_tokens() -> impl Iterator<Item = TokenId> {
    (0..generated::TOKEN_COUNT).filter_map(|index| u32::try_from(index).ok().map(TokenId))
}

fn lookup(table: &[(&str, u32)], key: &str) -> Option<TokenId> {
    table
        .binary_search_by_key(&key, |&(name, _)| name)
        .ok()
        .and_then(|position| table.get(position))
        .map(|&(_, id)| TokenId(id))
}

#[must_use]
pub fn token_by_uuid(uuid: &str) -> Option<TokenId> {
    lookup(&generated::UUIDS, uuid)
}

#[must_use]
pub fn token_by_legacy_key(key: &str) -> Option<TokenId> {
    lookup(&generated::LEGACY_KEYS, key)
}

/// Looks up by `legacyKey` or an equivalent name derived by `structured_key` in `build.rs`.
#[must_use]
pub fn token_by_name(name: &str) -> Option<TokenId> {
    lookup(&generated::LEGACY_KEYS, name).or_else(|| lookup(&generated::STRUCTURED_KEYS, name))
}

#[must_use]
pub fn resolve(token: TokenId, context: ModeContext) -> Option<TokenValue> {
    generated::VALUES
        .get(token.index())?
        .get(context.index())
        .copied()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT_DESKTOP: ModeContext = ModeContext {
        color_scheme: ColorScheme::Light,
        scale: Scale::Desktop,
        contrast: Contrast::Regular,
    };

    use crate::components::{
        BUTTON_ACCESSIBILITY, BadgeOptions, ButtonOptions, ButtonState, ButtonStyle, ButtonVariant,
        IconName, REPORTS, SddRole,
    };
    use std::cmp::Ordering;

    #[test]
    fn precedence_lists_follow_the_normative_examples() {
        assert_eq!(compare_precedences(&[60, 50], &[50]), Ordering::Greater);
        assert_eq!(compare_precedences(&[60, 50], &[70]), Ordering::Less);
        assert_eq!(compare_precedences(&[], &[50]), Ordering::Less);
        assert_eq!(compare_precedences(&[50], &[50]), Ordering::Equal);
    }

    #[test]
    fn disabled_drops_interaction_states() {
        let active = [ButtonState::Hover, ButtonState::Down, ButtonState::Disabled];
        assert_eq!(effective_states(&active), vec![ButtonState::Disabled]);
        let active = [ButtonState::Hover, ButtonState::KeyboardFocus];
        assert_eq!(effective_states(&active).len(), 2);
        assert_eq!(
            interaction_precedences(&active),
            vec![
                ButtonState::KeyboardFocus.precedence(),
                ButtonState::Hover.precedence()
            ]
        );
    }

    #[test]
    fn button_defaults_follow_the_declaration() {
        let options = ButtonOptions::default();
        assert_eq!(options.variant, ButtonVariant::Primary);
        assert_eq!(options.style, ButtonStyle::Fill);
        assert!(options.static_color.is_none());
        assert!(options.validate().is_ok());
    }

    #[test]
    fn button_constraints_reject_invalid_combinations() {
        let outline_accent = ButtonOptions {
            style: ButtonStyle::Outline,
            variant: ButtonVariant::Accent,
            ..ButtonOptions::default()
        };
        assert!(outline_accent.validate().is_err());
        let icon_only_without_icon = ButtonOptions {
            is_label_hidden: true,
            ..ButtonOptions::default()
        };
        assert!(icon_only_without_icon.validate().is_err());
        let icon_only = ButtonOptions {
            is_label_hidden: true,
            icon: Some(IconName::Add),
            ..ButtonOptions::default()
        };
        assert!(icon_only.validate().is_ok());
    }

    #[test]
    fn validate_exists_without_constraints_and_icon_is_typed() {
        let badge = BadgeOptions {
            icon: Some(IconName::Add),
            ..BadgeOptions::default()
        };
        assert_eq!(badge.icon, Some(IconName::Add));
        assert!(badge.validate().is_ok());
    }

    #[test]
    fn accessibility_is_generated() {
        assert_eq!(BUTTON_ACCESSIBILITY.role, Some(SddRole::Button));
        assert_eq!(BUTTON_ACCESSIBILITY.focusable, Some(true));
    }

    #[test]
    fn reports_cover_every_declaration_without_loss() {
        assert_eq!(REPORTS.len(), 97);
        for report in &REPORTS {
            assert_eq!(
                report.options,
                report.generated_options + report.unsupported_options.len(),
                "{}",
                report.name
            );
            assert!(
                report.enforced_constraints <= report.constraints,
                "{}",
                report.name
            );
        }
    }

    #[test]
    fn tokens_exist() {
        assert!(token_count() > 0);
        assert_eq!(all_tokens().count(), token_count());
    }

    #[test]
    fn legacy_key_round_trips_through_uuid_table() {
        let id = token_by_legacy_key("checkbox-control-size-medium");
        assert!(id.is_some());
        assert_eq!(
            resolve(id.unwrap_or(TokenId(0)), LIGHT_DESKTOP),
            Some(TokenValue::Length(16.0))
        );
    }

    #[test]
    fn structured_names_resolve_like_legacy_names() {
        for (name, desktop, mobile) in [
            ("component-height-100", 32.0, 40.0),
            ("corner-radius-100", 4.0, 4.0),
        ] {
            let id = token_by_name(name);
            assert!(id.is_some(), "{name}");
            let at = |scale| {
                id.and_then(|id| {
                    resolve(
                        id,
                        ModeContext {
                            scale,
                            ..LIGHT_DESKTOP
                        },
                    )
                })
            };
            assert_eq!(
                at(Scale::Desktop),
                Some(TokenValue::Length(desktop)),
                "{name}"
            );
            assert_eq!(
                at(Scale::Mobile),
                Some(TokenValue::Length(mobile)),
                "{name}"
            );
        }
        assert_eq!(
            token_by_name("checkbox-control-size-medium"),
            token_by_legacy_key("checkbox-control-size-medium")
        );
    }

    #[test]
    fn unknown_keys_are_absent() {
        assert_eq!(token_by_name("no-such-token"), None);
        assert_eq!(token_by_legacy_key("no-such-token"), None);
        assert_eq!(token_by_uuid("no-such-uuid"), None);
    }

    #[test]
    fn context_indices_are_unique() {
        let mut seen = [false; ModeContext::COUNT];
        for color_scheme in [
            ColorScheme::Light,
            ColorScheme::Dark,
            ColorScheme::Wireframe,
        ] {
            for scale in [Scale::Desktop, Scale::Mobile] {
                for contrast in [Contrast::Regular, Contrast::High] {
                    let index = ModeContext {
                        color_scheme,
                        scale,
                        contrast,
                    }
                    .index();
                    let first_visit = seen
                        .get_mut(index)
                        .is_some_and(|flag| !std::mem::replace(flag, true));
                    assert!(first_visit);
                }
            }
        }
        assert!(seen.iter().all(|&s| s));
    }
}
