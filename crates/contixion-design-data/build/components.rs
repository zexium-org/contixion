//! `data/components/*.json` から、部品ごとの型を生成する。
//!
//! 生成物 (D-S3 b, c): `<Name>Options` と option 値の列挙体、`Default`、`validate` (error の制約。
//! 制約のない部品にも常に生成し、将来の制約追加で呼び出し側が変わらないようにする)、
//! `workflow-icon` 参照の option は文字列でなく `IconName` として生成する。
//! `<Name>State`、`<Name>Slot`、`<Name>Part`、`<NAME>_ACCESSIBILITY`、全部品の `REPORTS`。
//! 配列とオブジェクトの option は表現しない。`REPORTS` の `unsupported_options` に列挙する。
//! 宣言の不整合はビルドを失敗させるが、参照先のない `contains`、`part`、`presentIn` は除外する。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::mem;
use std::path::Path;

use serde_json::Value;

use super::{BuildResult, json_files, str_field};

const KEYWORDS: [&str; 38] = [
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "try",
];

/// 解釈順の優先度が正本で定義された状態 (`state-model.md` の canonical vocabulary)。
const CANONICAL_PRECEDENCE: [(&str, u32); 3] =
    [("hover", 50), ("keyboard-focus", 60), ("down", 70)];

struct Choice {
    variant: String,
    source: String,
}

enum Kind {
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

struct Field {
    source: String,
    name: String,
    kind: Kind,
}

#[derive(Default)]
struct Vocabulary {
    roles: BTreeSet<String>,
    intents: BTreeSet<String>,
    keyboard_intents: BTreeSet<String>,
}

struct Report {
    name: String,
    options: usize,
    generated: usize,
    unsupported: Vec<String>,
    constraints: usize,
    enforced: usize,
    states: usize,
    slots: usize,
    anatomy: usize,
}

fn words(text: &str) -> Vec<String> {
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

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn starts_with_digit(text: &str) -> bool {
    text.chars().next().is_some_and(|ch| ch.is_ascii_digit())
}

fn pascal(text: &str) -> String {
    let mut name: String = words(text).iter().map(|word| capitalize(word)).collect();
    if name.is_empty() || starts_with_digit(&name) {
        name.insert(0, 'N');
    }
    if name == "Self" {
        name.push('_');
    }
    name
}

fn snake(text: &str) -> String {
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
fn match_arms(entries: &[(String, String)]) -> String {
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

fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn parse_field(component: &str, source: &str, spec: &Value) -> BuildResult<Option<Field>> {
    let name = snake(source);
    let declared = str_field(spec, "type");
    let make = |kind| -> BuildResult<Option<Field>> {
        Ok(Some(Field {
            source: source.to_owned(),
            name: name.clone(),
            kind,
        }))
    };
    if let Some(reference) = spec.get("$ref").and_then(Value::as_str)
        && declared.is_none()
    {
        return make(if reference.ends_with("/workflow-icon.json") {
            Kind::Icon
        } else {
            Kind::Reference
        });
    }
    if let Some(values) = spec.get("values").and_then(Value::as_array) {
        let numeric = declared == Some("number");
        let mut choices: Vec<Choice> = Vec::new();
        for value in values {
            let text = value
                .get("value")
                .and_then(text_of)
                .ok_or_else(|| format!("{component}.{source}: values の value が不正"))?;
            let variant = if numeric {
                format!("N{}", text.replace(['.', '-'], "_"))
            } else {
                pascal(&text)
            };
            if choices.iter().any(|choice| choice.variant == variant) {
                return Err(format!("{component}.{source}: 値 {variant} が重複している").into());
            }
            choices.push(Choice {
                variant,
                source: text,
            });
        }
        let default = match spec.get("default") {
            None => None,
            Some(value) => {
                let wanted = text_of(value)
                    .ok_or_else(|| format!("{component}.{source}: default が不正"))?;
                let position = choices.iter().position(|choice| {
                    choice.source == wanted
                        || (numeric
                            && choice.source.parse::<f64>().ok() == wanted.parse::<f64>().ok())
                });
                Some(position.ok_or_else(|| {
                    format!("{component}.{source}: default {wanted} が values にない")
                })?)
            }
        };
        let type_name = format!("{}{}", pascal(component), pascal(source));
        return make(Kind::Choice {
            type_name,
            choices,
            default,
            numeric,
        });
    }
    match declared {
        Some("boolean") => make(Kind::Flag {
            default: spec
                .get("default")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }),
        Some("string") => make(Kind::Text {
            default: str_field(spec, "default").map(str::to_owned),
        }),
        Some("number") => make(Kind::Number {
            default: spec.get("default").and_then(Value::as_f64),
        }),
        _ => Ok(None),
    }
}

impl Kind {
    fn rust_type(&self) -> String {
        match self {
            Self::Flag { .. } => "bool".to_owned(),
            Self::Choice {
                type_name, default, ..
            } => {
                if default.is_some() {
                    type_name.clone()
                } else {
                    format!("Option<{type_name}>")
                }
            }
            Self::Text { default } => {
                if default.is_some() {
                    "String".to_owned()
                } else {
                    "Option<String>".to_owned()
                }
            }
            Self::Number { default } => {
                if default.is_some() {
                    "f64".to_owned()
                } else {
                    "Option<f64>".to_owned()
                }
            }
            Self::Reference => "Option<String>".to_owned(),
            Self::Icon => "Option<IconName>".to_owned(),
        }
    }

    fn default_expr(&self) -> String {
        match self {
            Self::Flag { default } => default.to_string(),
            Self::Choice {
                type_name,
                choices,
                default,
                ..
            } => default
                .and_then(|position| choices.get(position))
                .map_or_else(
                    || "None".to_owned(),
                    |choice| format!("{type_name}::{}", choice.variant),
                ),
            Self::Text { default } => default.as_ref().map_or_else(
                || "None".to_owned(),
                |text| format!("String::from({text:?})"),
            ),
            Self::Number { default } => {
                default.map_or_else(|| "None".to_owned(), |v| format!("{v:?}"))
            }
            Self::Reference | Self::Icon => "None".to_owned(),
        }
    }

    /// `#[derive(Default)]` が同じ値を作る。
    fn derivable(&self) -> bool {
        match self {
            Self::Flag { default } => !default,
            Self::Choice { .. } | Self::Reference | Self::Icon => true,
            Self::Text { default } => default.is_none(),
            Self::Number { default } => default.is_none_or(|v| v.abs() < f64::EPSILON),
        }
    }
}

fn choice_enum(out: &mut String, kind: &Kind) {
    let Kind::Choice {
        type_name,
        choices,
        default,
        numeric,
    } = kind
    else {
        return;
    };
    let derive = if default.is_some() {
        "Debug, Clone, Copy, PartialEq, Eq, Hash, Default"
    } else {
        "Debug, Clone, Copy, PartialEq, Eq, Hash"
    };
    let _ = writeln!(out, "#[derive({derive})]\npub enum {type_name} {{");
    for (position, choice) in choices.iter().enumerate() {
        if *default == Some(position) {
            out.push_str("    #[default]\n");
        }
        let _ = writeln!(out, "    {},", choice.variant);
    }
    out.push_str("}\n\n");
    let (method, ret) = if *numeric {
        ("value", "f64")
    } else {
        ("as_str", "&'static str")
    };
    let entries: Vec<(String, String)> = choices
        .iter()
        .map(|choice| {
            let body = if *numeric {
                choice
                    .source
                    .parse::<f64>()
                    .map_or_else(|_| "f64::NAN".to_owned(), |v| format!("{v:?}"))
            } else {
                format!("{:?}", choice.source)
            };
            (format!("Self::{}", choice.variant), body)
        })
        .collect();
    let _ = write!(
        out,
        "impl {type_name} {{\n    #[must_use]\n    pub const fn {method}(self) -> {ret} {{\n        match self {{\n{}        }}\n    }}\n}}\n\n",
        match_arms(&entries)
    );
}

/// clippy の `struct_field_names`: 3 個以上の全フィールドが同じ接頭辞または接尾辞を持つ。
fn shares_affix(fields: &[Field]) -> bool {
    if fields.len() < 3 {
        return false;
    }
    let parts: Vec<Vec<&str>> = fields.iter().map(|f| f.name.split('_').collect()).collect();
    let first = parts
        .iter()
        .map(|p| p.first().copied())
        .collect::<BTreeSet<_>>();
    let last = parts
        .iter()
        .map(|p| p.last().copied())
        .collect::<BTreeSet<_>>();
    let multiword = parts.iter().all(|p| p.len() > 1);
    multiword && (first.len() == 1 || last.len() == 1)
}

/// 条件の原子式。`(成立, 不成立)` の式を持つ。否定は式の書き換えで作り、`!` の二重化を避ける。
type Atom = (String, String);

fn negate(expr: &str) -> String {
    expr.strip_prefix('!')
        .map_or_else(|| format!("!{expr}"), str::to_owned)
}

fn condition(field: &Field, spec: &Value) -> Option<Atom> {
    let access = format!("self.{}", field.name);
    match &field.kind {
        Kind::Flag { .. } => spec.as_bool().map(|flag| {
            let expr = if flag { access } else { format!("!{access}") };
            let opposite = negate(&expr);
            (expr, opposite)
        }),
        Kind::Choice {
            type_name,
            choices,
            default,
            ..
        } => {
            let wanted: Vec<&str> = match spec {
                Value::String(text) => vec![text.as_str()],
                Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
                _ => return present(field, spec, &access),
            };
            let variants: Option<Vec<String>> = wanted
                .iter()
                .map(|text| {
                    choices
                        .iter()
                        .find(|choice| choice.source == *text)
                        .map(|choice| format!("{type_name}::{}", choice.variant))
                })
                .collect();
            let pattern = variants?.join(" | ");
            let expr = if default.is_some() {
                format!("matches!({access}, {pattern})")
            } else {
                format!("matches!({access}, Some({pattern}))")
            };
            let opposite = negate(&expr);
            Some((expr, opposite))
        }
        _ => present(field, spec, &access),
    }
}

/// `{ "present": bool }` を `Option` または文字列の判定式にする。
fn present(field: &Field, spec: &Value, access: &str) -> Option<Atom> {
    let wanted = spec.get("present")?.as_bool()?;
    let (has, lacks) = match &field.kind {
        Kind::Text { default: Some(_) } => (
            format!("!{access}.is_empty()"),
            format!("{access}.is_empty()"),
        ),
        Kind::Flag { .. }
        | Kind::Number { default: Some(_) }
        | Kind::Choice {
            default: Some(_), ..
        } => {
            return None;
        }
        _ => (format!("{access}.is_some()"), format!("{access}.is_none()")),
    };
    Some(if wanted { (has, lacks) } else { (lacks, has) })
}

/// 制約の `when` または `require` の翻訳結果。
enum Clause {
    /// 参照する option が生成されていない、または値の形式が未対応。
    Unsupported,
    Empty,
    Atoms(Vec<Atom>),
}

fn conjunction(fields: &[Field], spec: Option<&Value>) -> Clause {
    let Some(object) = spec.and_then(Value::as_object) else {
        return Clause::Empty;
    };
    let mut atoms = Vec::new();
    for (key, value) in object {
        let Some(atom) = fields
            .iter()
            .find(|field| field.source == *key)
            .and_then(|field| condition(field, value))
        else {
            return Clause::Unsupported;
        };
        atoms.push(atom);
    }
    if atoms.is_empty() {
        Clause::Empty
    } else {
        Clause::Atoms(atoms)
    }
}

struct Component<'a> {
    name: &'a str,
    type_name: String,
    declaration: &'a Value,
}

impl Component<'_> {
    fn array(&self, key: &str) -> &[Value] {
        self.declaration
            .get(key)
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }
}

fn options_code(
    out: &mut String,
    component: &Component<'_>,
    report: &mut Report,
) -> BuildResult<()> {
    let mut fields: Vec<Field> = Vec::new();
    if let Some(options) = component
        .declaration
        .get("options")
        .and_then(Value::as_object)
    {
        report.options = options.len();
        for (source, spec) in options {
            match parse_field(component.name, source, spec)? {
                Some(field) => {
                    if fields.iter().any(|existing| existing.name == field.name) {
                        return Err(format!(
                            "{}: フィールド名 {} が重複している",
                            component.name, field.name
                        )
                        .into());
                    }
                    fields.push(field);
                }
                None => report.unsupported.push(source.clone()),
            }
        }
    }
    report.generated = fields.len();
    for field in &fields {
        choice_enum(out, &field.kind);
    }
    let type_name = format!("{}Options", component.type_name);
    let has_float = fields.iter().any(|f| matches!(f.kind, Kind::Number { .. }));
    let derivable = fields.iter().all(|f| f.kind.derivable());
    let mut derive = vec!["Debug", "Clone", "PartialEq"];
    if !has_float {
        derive.push("Eq");
    }
    if derivable {
        derive.push("Default");
    }
    let bools = fields
        .iter()
        .filter(|f| matches!(f.kind, Kind::Flag { .. }))
        .count();
    let _ = writeln!(out, "#[derive({})]", derive.join(", "));
    if bools > 3 {
        out.push_str(
            "#[expect(clippy::struct_excessive_bools, reason = \"SDD の option 宣言に従う\")]\n",
        );
    }
    if shares_affix(&fields) {
        out.push_str(
            "#[expect(clippy::struct_field_names, reason = \"SDD の option 名に従う\")]\n",
        );
    }
    if fields.is_empty() {
        let _ = writeln!(out, "pub struct {type_name};\n");
    } else {
        let _ = writeln!(out, "pub struct {type_name} {{");
        for field in &fields {
            let _ = writeln!(out, "    pub {}: {},", field.name, field.kind.rust_type());
        }
        out.push_str("}\n\n");
    }
    if !derivable {
        let mut inits = String::new();
        for f in &fields {
            let _ = writeln!(inits, "            {}: {},", f.name, f.kind.default_expr());
        }
        let _ = write!(
            out,
            "impl Default for {type_name} {{\n    fn default() -> Self {{\n        Self {{\n{inits}        }}\n    }}\n}}\n\n"
        );
    }
    constraints_code(out, component, &type_name, &fields, report);
    Ok(())
}

fn constraints_code(
    out: &mut String,
    component: &Component<'_>,
    type_name: &str,
    fields: &[Field],
    report: &mut Report,
) {
    let mut checks = String::new();
    for constraint in component.array("constraints") {
        report.constraints += 1;
        if str_field(constraint, "severity") != Some("error") {
            continue;
        }
        let (when, Clause::Atoms(require)) = (
            conjunction(fields, constraint.get("when")),
            conjunction(fields, constraint.get("require")),
        ) else {
            continue;
        };
        let mut terms: Vec<String> = match when {
            Clause::Unsupported => continue,
            Clause::Empty => Vec::new(),
            Clause::Atoms(atoms) => atoms.into_iter().map(|atom| atom.0).collect(),
        };
        let violated: Vec<String> = require.into_iter().map(|atom| atom.1).collect();
        terms.push(if violated.len() > 1 {
            format!("({})", violated.join(" || "))
        } else {
            violated.join("")
        });
        let guard = terms.join(" && ");
        let description = str_field(constraint, "description").unwrap_or_default();
        let _ = write!(
            checks,
            "        if {guard} {{\n            return Err(OptionError {{ component: {:?}, description: {description:?} }});\n        }}\n",
            component.name
        );
        report.enforced += 1;
    }
    let _ = write!(
        out,
        "impl {type_name} {{\n    /// error の制約に違反する組合せを検出する。\n    ///\n    /// # Errors\n    ///\n    /// 制約に違反する場合は、その説明を返す。\n    pub const fn validate(&self) -> Result<(), OptionError> {{\n{checks}        Ok(())\n    }}\n}}\n\n"
    );
}

struct StateEntry {
    variant: String,
    name: String,
    trigger: &'static str,
    precedence: u64,
}

fn states_code(
    out: &mut String,
    component: &Component<'_>,
    report: &mut Report,
) -> BuildResult<()> {
    let states = component.array("states");
    report.states = states.len();
    if states.is_empty() {
        return Ok(());
    }
    let type_name = format!("{}State", component.type_name);
    let mut entries: Vec<StateEntry> = Vec::new();
    for state in states {
        let name = str_field(state, "name")
            .ok_or_else(|| format!("{}: state の name がない", component.name))?;
        let precedence = state
            .get("precedence")
            .and_then(Value::as_u64)
            .or_else(|| {
                CANONICAL_PRECEDENCE
                    .iter()
                    .find(|(canonical, _)| *canonical == name)
                    .map(|&(_, value)| u64::from(value))
            })
            .unwrap_or(0);
        let trigger = match str_field(state, "trigger") {
            Some("prop") => "Some(StateTrigger::Prop)",
            Some("interaction") => "Some(StateTrigger::Interaction)",
            _ => "None",
        };
        if entries.iter().any(|entry| entry.variant == pascal(name)) {
            return Err(format!("{}: state {name} が重複している", component.name).into());
        }
        entries.push(StateEntry {
            variant: pascal(name),
            name: name.to_owned(),
            trigger,
            precedence,
        });
    }
    let mut variants = String::new();
    let mut all = String::new();
    for entry in &entries {
        let _ = writeln!(variants, "    {},", entry.variant);
        let _ = write!(all, "Self::{}, ", entry.variant);
    }
    let pick = |body: &dyn Fn(&StateEntry) -> String| {
        let arms: Vec<(String, String)> = entries
            .iter()
            .map(|entry| (format!("Self::{}", entry.variant), body(entry)))
            .collect();
        match_arms(&arms)
    };
    let _ = write!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {type_name} {{\n{variants}}}\n\nimpl {type_name} {{\n    pub const ALL: [Self; {}] = [{all}];\n}}\n\nimpl StateKind for {type_name} {{\n    fn name(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n\n    fn trigger(self) -> Option<StateTrigger> {{\n        match self {{\n{}        }}\n    }}\n\n    fn precedence(self) -> u32 {{\n        match self {{\n{}        }}\n    }}\n}}\n\n",
        entries.len(),
        pick(&|entry| format!("{:?}", entry.name)),
        pick(&|entry| entry.trigger.to_owned()),
        pick(&|entry| entry.precedence.to_string()),
    );
    Ok(())
}

fn anatomy_code(
    out: &mut String,
    component: &Component<'_>,
    report: &mut Report,
) -> BuildResult<BTreeSet<String>> {
    let anatomy = component.array("anatomy");
    report.anatomy = anatomy.len();
    let mut known = BTreeSet::new();
    if anatomy.is_empty() {
        return Ok(known);
    }
    let type_name = format!("{}Part", component.type_name);
    let mut parts: Vec<(String, &Value)> = Vec::new();
    for part in anatomy {
        let name = str_field(part, "name")
            .ok_or_else(|| format!("{}: anatomy の name がない", component.name))?;
        if !known.insert(name.to_owned()) {
            return Err(format!("{}: anatomy {name} が重複している", component.name).into());
        }
        parts.push((name.to_owned(), part));
    }
    let variant_of = |name: &str| format!("Self::{}", pascal(name));
    let mut variants = String::new();
    let mut all = String::new();
    for (name, _) in &parts {
        let _ = writeln!(variants, "    {},", pascal(name));
        let _ = write!(all, "{}, ", variant_of(name));
    }
    let names: Vec<(String, String)> = parts
        .iter()
        .map(|(n, _)| (variant_of(n), format!("{n:?}")))
        .collect();
    let required: Vec<String> = parts
        .iter()
        .filter(|(_, part)| part.get("required").and_then(Value::as_bool) == Some(true))
        .map(|(name, _)| variant_of(name))
        .collect();
    let _ = write!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {type_name} {{\n{variants}}}\n\nimpl {type_name} {{\n    pub const ALL: [Self; {}] = [{all}];\n    pub const REQUIRED: &[Self] = &[{}];\n\n    #[must_use]\n    pub const fn name(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n",
        parts.len(),
        required.join(", "),
        match_arms(&names)
    );
    let contains: Vec<(String, String)> = parts
        .iter()
        .map(|(name, part)| {
            let inner: Vec<String> = part
                .get("contains")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|child| known.contains(*child))
                .map(variant_of)
                .collect();
            (variant_of(name), format!("&[{}]", inner.join(", ")))
        })
        .collect();
    if contains.iter().any(|(_, body)| body != "&[]") {
        let _ = write!(
            out,
            "\n    #[must_use]\n    pub const fn contains(self) -> &'static [Self] {{\n        match self {{\n{}        }}\n    }}\n",
            match_arms(&contains)
        );
    }
    let present: Vec<(String, String)> = parts
        .iter()
        .map(|(name, part)| {
            let states: Vec<String> = part
                .get("presentIn")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|state| format!("{state:?}"))
                .collect();
            (variant_of(name), format!("&[{}]", states.join(", ")))
        })
        .collect();
    if present.iter().any(|(_, body)| body != "&[]") {
        let _ = write!(
            out,
            "\n    #[must_use]\n    pub const fn present_in(self) -> &'static [&'static str] {{\n        match self {{\n{}        }}\n    }}\n",
            match_arms(&present)
        );
    }
    out.push_str("}\n\n");
    Ok(known)
}

fn slots_code(
    out: &mut String,
    component: &Component<'_>,
    parts: &BTreeSet<String>,
    report: &mut Report,
) -> BuildResult<()> {
    let slots = component.array("slots");
    report.slots = slots.len();
    if slots.is_empty() {
        return Ok(());
    }
    let type_name = format!("{}Slot", component.type_name);
    let mut entries: Vec<(String, &Value)> = Vec::new();
    for slot in slots {
        let name = str_field(slot, "name")
            .ok_or_else(|| format!("{}: slot の name がない", component.name))?;
        if entries
            .iter()
            .any(|(existing, _)| pascal(existing) == pascal(name))
        {
            return Err(format!("{}: slot {name} が重複している", component.name).into());
        }
        entries.push((name.to_owned(), slot));
    }
    let variant_of = |name: &str| format!("Self::{}", pascal(name));
    let mut variants = String::new();
    let mut all = String::new();
    for (n, _) in &entries {
        let _ = writeln!(variants, "    {},", pascal(n));
        let _ = write!(all, "{}, ", variant_of(n));
    }
    let names: Vec<(String, String)> = entries
        .iter()
        .map(|(n, _)| (variant_of(n), format!("{n:?}")))
        .collect();
    let _ = write!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {type_name} {{\n{variants}}}\n\nimpl {type_name} {{\n    pub const ALL: [Self; {}] = [{all}];\n\n    #[must_use]\n    pub const fn name(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n",
        entries.len(),
        match_arms(&names)
    );
    let part_type = format!("{}Part", component.type_name);
    let part_of: Vec<(String, String)> = entries
        .iter()
        .map(|(name, slot)| {
            let body = str_field(slot, "part")
                .filter(|part| parts.contains(*part))
                .map_or_else(
                    || "None".to_owned(),
                    |part| format!("Some({part_type}::{})", pascal(part)),
                );
            (variant_of(name), body)
        })
        .collect();
    if part_of.iter().any(|(_, body)| body != "None") {
        let _ = write!(
            out,
            "\n    #[must_use]\n    pub const fn part(self) -> Option<{part_type}> {{\n        match self {{\n{}        }}\n    }}\n",
            match_arms(&part_of)
        );
    }
    let collections: Vec<String> = entries
        .iter()
        .filter(|(_, slot)| slot.get("collection").and_then(Value::as_bool) == Some(true))
        .map(|(name, _)| variant_of(name))
        .collect();
    if !collections.is_empty() {
        let _ = write!(
            out,
            "\n    #[must_use]\n    pub const fn is_collection(self) -> bool {{\n        matches!(self, {})\n    }}\n",
            collections.join(" | ")
        );
    }
    for bound in ["min", "max"] {
        let arms: Vec<(String, String)> = entries
            .iter()
            .map(|(name, slot)| {
                let body = slot
                    .get(bound)
                    .and_then(Value::as_u64)
                    .map_or_else(|| "None".to_owned(), |n| format!("Some({n})"));
                (variant_of(name), body)
            })
            .collect();
        if arms.iter().any(|(_, body)| body != "None") {
            let _ = write!(
                out,
                "\n    #[must_use]\n    pub const fn {bound}(self) -> Option<u32> {{\n        match self {{\n{}        }}\n    }}\n",
                match_arms(&arms)
            );
        }
    }
    out.push_str("}\n\n");
    Ok(())
}

fn accessibility_code(out: &mut String, component: &Component<'_>, vocabulary: &Vocabulary) {
    let Some(accessibility) = component.declaration.get("accessibility") else {
        return;
    };
    let list = |key: &str, prefix: &str| -> String {
        accessibility
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|word| format!("{prefix}::{}", pascal(word)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let role = str_field(accessibility, "role")
        .filter(|role| vocabulary.roles.contains(*role))
        .map_or_else(
            || "None".to_owned(),
            |role| format!("Some(SddRole::{})", pascal(role)),
        );
    let focusable = accessibility
        .get("focusable")
        .and_then(Value::as_bool)
        .map_or_else(|| "None".to_owned(), |flag| format!("Some({flag})"));
    let _ = write!(
        out,
        "pub const {}_ACCESSIBILITY: Accessibility = Accessibility {{\n    role: {role},\n    intents: &[{}],\n    focusable: {focusable},\n    keyboard_intents: &[{}],\n}};\n\n",
        snake(component.name).to_uppercase(),
        list("intents", "SddIntent"),
        list("keyboardIntents", "SddKeyboardIntent"),
    );
}

fn vocabulary_code(out: &mut String, vocabulary: &Vocabulary) {
    for (name, set) in [
        ("SddRole", &vocabulary.roles),
        ("SddIntent", &vocabulary.intents),
        ("SddKeyboardIntent", &vocabulary.keyboard_intents),
    ] {
        let mut variants = String::new();
        for word in set {
            let _ = writeln!(variants, "    {},", pascal(word));
        }
        let arms: Vec<(String, String)> = set
            .iter()
            .map(|word| (format!("Self::{}", pascal(word)), format!("{word:?}")))
            .collect();
        let _ = write!(
            out,
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {name} {{\n{variants}}}\n\nimpl {name} {{\n    #[must_use]\n    pub const fn as_str(self) -> &'static str {{\n        match self {{\n{}        }}\n    }}\n}}\n\n",
            match_arms(&arms)
        );
    }
    out.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct Accessibility {\n    pub role: Option<SddRole>,\n    pub intents: &'static [SddIntent],\n    pub focusable: Option<bool>,\n    pub keyboard_intents: &'static [SddKeyboardIntent],\n}\n\n",
    );
}

fn collect_vocabulary(declarations: &[Value]) -> Vocabulary {
    let mut vocabulary = Vocabulary::default();
    for declaration in declarations {
        let Some(accessibility) = declaration.get("accessibility") else {
            continue;
        };
        if let Some(role) = str_field(accessibility, "role") {
            vocabulary.roles.insert(role.to_owned());
        }
        for (key, set) in [
            ("intents", &mut vocabulary.intents),
            ("keyboardIntents", &mut vocabulary.keyboard_intents),
        ] {
            let words = accessibility
                .get(key)
                .and_then(Value::as_array)
                .into_iter()
                .flatten();
            set.extend(words.filter_map(Value::as_str).map(str::to_owned));
        }
    }
    vocabulary
}

fn reports_code(out: &mut String, reports: &[Report]) {
    out.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct ComponentReport {\n    pub name: &'static str,\n    pub options: usize,\n    pub generated_options: usize,\n    pub unsupported_options: &'static [&'static str],\n    pub constraints: usize,\n    pub enforced_constraints: usize,\n    pub states: usize,\n    pub slots: usize,\n    pub anatomy: usize,\n}\n\n",
    );
    let _ = writeln!(
        out,
        "pub static REPORTS: [ComponentReport; {}] = [",
        reports.len()
    );
    for report in reports {
        let unsupported: Vec<String> = report
            .unsupported
            .iter()
            .map(|name| format!("{name:?}"))
            .collect();
        let _ = writeln!(
            out,
            "    ComponentReport {{ name: {:?}, options: {}, generated_options: {}, unsupported_options: &[{}], constraints: {}, enforced_constraints: {}, states: {}, slots: {}, anatomy: {} }},",
            report.name,
            report.options,
            report.generated,
            unsupported.join(", "),
            report.constraints,
            report.enforced,
            report.states,
            report.slots,
            report.anatomy
        );
    }
    out.push_str("];\n");
}

pub fn generate(data: &Path) -> BuildResult<String> {
    let mut declarations = Vec::new();
    for path in json_files(&data.join("components"))? {
        let value: Value = serde_json::from_str(&fs::read_to_string(&path)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        declarations.push(value);
    }
    let vocabulary = collect_vocabulary(&declarations);
    let mut out = String::new();
    vocabulary_code(&mut out, &vocabulary);

    let mut reports = Vec::new();
    let mut type_owner: BTreeMap<String, String> = BTreeMap::new();
    for declaration in &declarations {
        let name = str_field(declaration, "name").ok_or("部品宣言に name がない")?;
        let component = Component {
            name,
            type_name: pascal(name),
            declaration,
        };
        let mut report = Report {
            name: name.to_owned(),
            options: 0,
            generated: 0,
            unsupported: Vec::new(),
            constraints: 0,
            enforced: 0,
            states: 0,
            slots: 0,
            anatomy: 0,
        };
        let mut body = String::new();
        options_code(&mut body, &component, &mut report)?;
        states_code(&mut body, &component, &mut report)?;
        let parts = anatomy_code(&mut body, &component, &mut report)?;
        slots_code(&mut body, &component, &parts, &mut report)?;
        accessibility_code(&mut body, &component, &vocabulary);
        for line in body.lines() {
            let declared = line
                .strip_prefix("pub enum ")
                .or_else(|| line.strip_prefix("pub struct "))
                .map(|rest| rest.trim_end_matches([' ', '{', ';']).to_owned());
            if let Some(declared) = declared
                && let Some(previous) = type_owner.insert(declared.clone(), name.to_owned())
            {
                return Err(format!("型名 {declared} が {previous} と {name} で衝突する").into());
            }
        }
        out.push_str(&body);
        reports.push(report);
    }
    reports_code(&mut out, &reports);
    Ok(out)
}
