use super::*;

pub(super) fn options_code(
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
                            "{}: duplicate field name {}",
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
            "#[expect(clippy::struct_excessive_bools, reason = \"follows the SDD option declaration\")]\n",
        );
    }
    if shares_affix(&fields) {
        out.push_str(
            "#[expect(clippy::struct_field_names, reason = \"follows the SDD option names\")]\n",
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

pub(super) fn constraints_code(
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
        "impl {type_name} {{\n    /// Detects combinations that violate error constraints.\n    ///\n    /// # Errors\n    ///\n    /// Returns a description of the violated constraint.\n    pub const fn validate(&self) -> Result<(), OptionError> {{\n{checks}        Ok(())\n    }}\n}}\n\n"
    );
}

pub(super) struct StateEntry {
    pub(super) variant: String,
    pub(super) name: String,
    pub(super) trigger: &'static str,
    pub(super) precedence: u64,
}

pub(super) fn states_code(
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
            .ok_or_else(|| format!("{}: state has no name", component.name))?;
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
            return Err(format!("{}: duplicate state {name}", component.name).into());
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
