use super::*;
use std::collections::BTreeSet;

pub(super) fn anatomy_code(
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
            .ok_or_else(|| format!("{}: anatomy has no name", component.name))?;
        if !known.insert(name.to_owned()) {
            return Err(format!("{}: duplicate anatomy {name}", component.name).into());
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

pub(super) fn slots_code(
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
            .ok_or_else(|| format!("{}: slot has no name", component.name))?;
        if entries
            .iter()
            .any(|(existing, _)| pascal(existing) == pascal(name))
        {
            return Err(format!("{}: duplicate slot {name}", component.name).into());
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

pub(super) fn accessibility_code(
    out: &mut String,
    component: &Component<'_>,
    vocabulary: &Vocabulary,
) {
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
