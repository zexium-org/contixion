use super::*;
use std::collections::BTreeSet;

pub(super) const KEYWORDS: [&str; 38] = [
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "try",
];

/// 解釈順の優先度が正本で定義された状態 (`state-model.md` の canonical vocabulary)。
pub(super) const CANONICAL_PRECEDENCE: [(&str, u32); 3] =
    [("hover", 50), ("keyboard-focus", 60), ("down", 70)];

pub(super) struct Choice {
    pub(super) variant: String,
    pub(super) source: String,
}

pub(super) enum Kind {
    Flag {
        default: bool,
    },
    Choice {
        type_name: String,
        choices: Vec<Choice>,
        default: Option<usize>,
        numeric: bool,
    },
    Text {
        default: Option<String>,
    },
    Number {
        default: Option<f64>,
    },
    Reference,
    /// `$ref` が `workflow-icon` の option。描画側と同じ `IconName` で保持する。
    Icon,
}

pub(super) struct Field {
    pub(super) source: String,
    pub(super) name: String,
    pub(super) kind: Kind,
}

#[derive(Default)]
pub(super) struct Vocabulary {
    pub(super) roles: BTreeSet<String>,
    pub(super) intents: BTreeSet<String>,
    pub(super) keyboard_intents: BTreeSet<String>,
}

pub(super) struct Report {
    pub(super) name: String,
    pub(super) options: usize,
    pub(super) generated: usize,
    pub(super) unsupported: Vec<String>,
    pub(super) constraints: usize,
    pub(super) enforced: usize,
    pub(super) states: usize,
    pub(super) slots: usize,
    pub(super) anatomy: usize,
}

pub(super) fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut previous_lower = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            if ch.is_uppercase() && previous_lower && !current.is_empty() {
                out.push(mem::take(&mut current));
            }
            current.push(ch);
            previous_lower = ch.is_lowercase() || ch.is_ascii_digit();
        } else {
            if !current.is_empty() {
                out.push(mem::take(&mut current));
            }
            previous_lower = false;
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

pub(super) fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

pub(super) fn starts_with_digit(text: &str) -> bool {
    text.chars().next().is_some_and(|ch| ch.is_ascii_digit())
}

pub(super) fn pascal(text: &str) -> String {
    let mut name: String = words(text).iter().map(|word| capitalize(word)).collect();
    if name.is_empty() || starts_with_digit(&name) {
        name.insert(0, 'N');
    }
    if name == "Self" {
        name.push('_');
    }
    name
}

pub(super) fn snake(text: &str) -> String {
    let lowered: Vec<String> = words(text).iter().map(|word| word.to_lowercase()).collect();
    let mut name = lowered.join("_");
    if name.is_empty() || starts_with_digit(&name) {
        name.insert_str(0, "n_");
    }
    if KEYWORDS.contains(&name.as_str()) {
        if ["self", "super", "crate"].contains(&name.as_str()) {
            name.push('_');
        } else {
            name.insert_str(0, "r#");
        }
    }
    name
}

/// `(パターン, 本体)` の列を、同じ本体ごとに `A | B => 本体` へまとめた `match` の腕にする。
pub(super) fn match_arms(entries: &[(String, String)]) -> String {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for (pattern, body) in entries {
        if let Some(group) = groups.iter_mut().find(|group| group.0 == body.as_str()) {
            group.1.push(pattern.as_str());
        } else {
            groups.push((body.as_str(), vec![pattern.as_str()]));
        }
    }
    let mut out = String::new();
    for (body, patterns) in groups {
        let _ = writeln!(out, "            {} => {body},", patterns.join(" | "));
    }
    out
}

pub(super) fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}
