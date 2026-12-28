use super::*;

pub(super) fn parse_field(
    component: &str,
    source: &str,
    spec: &Value,
) -> BuildResult<Option<Field>> {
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
    pub(super) fn rust_type(&self) -> String {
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

    pub(super) fn default_expr(&self) -> String {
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
    pub(super) fn derivable(&self) -> bool {
        match self {
            Self::Flag { default } => !default,
            Self::Choice { .. } | Self::Reference | Self::Icon => true,
            Self::Text { default } => default.is_none(),
            Self::Number { default } => default.is_none_or(|v| v.abs() < f64::EPSILON),
        }
    }
}

pub(super) fn choice_enum(out: &mut String, kind: &Kind) {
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
