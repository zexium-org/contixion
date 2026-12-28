use super::*;

pub(super) fn vocabulary_code(out: &mut String, vocabulary: &Vocabulary) {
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

pub(super) fn collect_vocabulary(declarations: &[Value]) -> Vocabulary {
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

pub(super) fn reports_code(out: &mut String, reports: &[Report]) {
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
