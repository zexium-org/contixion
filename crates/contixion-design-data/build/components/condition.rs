use super::*;
use std::collections::BTreeSet;

/// clippy の `struct_field_names`: 3 個以上の全フィールドが同じ接頭辞または接尾辞を持つ。
pub(super) fn shares_affix(fields: &[Field]) -> bool {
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
pub(super) type Atom = (String, String);

pub(super) fn negate(expr: &str) -> String {
    expr.strip_prefix('!')
        .map_or_else(|| format!("!{expr}"), str::to_owned)
}

pub(super) fn condition(field: &Field, spec: &Value) -> Option<Atom> {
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
pub(super) fn present(field: &Field, spec: &Value, access: &str) -> Option<Atom> {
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
pub(super) enum Clause {
    /// 参照する option が生成されていない、または値の形式が未対応。
    Unsupported,
    Empty,
    Atoms(Vec<Atom>),
}

pub(super) fn conjunction(fields: &[Field], spec: Option<&Value>) -> Clause {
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

pub(super) struct Component<'a> {
    pub(super) name: &'a str,
    pub(super) type_name: String,
    pub(super) declaration: &'a Value,
}

impl Component<'_> {
    pub(super) fn array(&self, key: &str) -> &[Value] {
        self.declaration
            .get(key)
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }
}
