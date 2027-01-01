use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::*;

pub(super) fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str()
}

pub(super) fn json_files(dir: &Path) -> BuildResult<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

pub(super) fn check_dataset(data: &Path, source: &Source) -> BuildResult<()> {
    let dataset: Value = serde_json::from_str(&fs::read_to_string(data.join("dataset.json"))?)?;
    if str_field(&dataset, "specVersion") != Some(source.spec_version.as_str()) {
        return Err("specVersion in dataset.json does not match source.toml".into());
    }
    if dataset.get("layoutRevision").and_then(Value::as_u64) != Some(source.layout_revision) {
        return Err("layoutRevision in dataset.json does not match source.toml".into());
    }
    Ok(())
}

pub(super) fn check_mode_sets(data: &Path) -> BuildResult<()> {
    let mut found: HashMap<String, (Vec<String>, String)> = HashMap::new();
    for path in json_files(&data.join("mode-sets"))? {
        let set: Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
        let name =
            str_field(&set, "name").ok_or_else(|| format!("{}: missing name", path.display()))?;
        let modes: Vec<String> = set
            .get("modes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|mode| {
                mode.as_str()
                    .or_else(|| mode.get("name").and_then(Value::as_str))
            })
            .map(str::to_owned)
            .collect();
        let default = str_field(&set, "default").unwrap_or_default().to_owned();
        found.insert(name.to_owned(), (modes, default));
    }
    for (name, modes, default) in MODE_SETS {
        let (found_modes, found_default) = found
            .get(name)
            .ok_or_else(|| format!("{name} is missing from mode-sets"))?;
        let same_modes = found_modes
            .iter()
            .map(String::as_str)
            .eq(modes.iter().copied());
        if !same_modes || found_default != default {
            return Err(format!("{name} in mode-sets does not match the enum in lib.rs").into());
        }
    }
    Ok(())
}

pub(super) fn load_rows(data: &Path) -> BuildResult<Vec<Row>> {
    let mut rows = Vec::new();
    for (directory, whole_file) in [("relationships", false), ("tokens", true)] {
        for path in json_files(&data.join(directory))? {
            let items: Vec<Value> = serde_json::from_str(&fs::read_to_string(&path)?)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            for item in &items {
                rows.push(
                    parse_row(item, whole_file).map_err(|e| format!("{}: {e}", path.display()))?,
                );
            }
        }
    }
    Ok(rows)
}

pub(super) fn parse_row(item: &Value, whole_file: bool) -> BuildResult<Row> {
    let uuid = str_field(item, "uuid").ok_or("missing uuid")?.to_owned();
    let name = item.get("name").and_then(Value::as_object);
    let options = item
        .get("scope")
        .and_then(|scope| scope.get("options"))
        .and_then(Value::as_object);
    let mode = |key: &str| -> Option<String> {
        name.and_then(|n| n.get(key))
            .or_else(|| options.and_then(|o| o.get(key)))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let legacy = item
        .get("legacyKey")
        .or_else(|| name.and_then(|n| n.get("legacyKey")))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let key = name
        .filter(|_| whole_file && legacy.is_none())
        .and_then(structured_key);
    Ok(Row {
        uuid,
        concept: str_field(item, "conceptId").map(str::to_owned),
        key,
        modes: MODE_SETS.map(|(key, _, _)| mode(key)),
        value: item.get("value").cloned(),
        reference: str_field(item, "$ref").map(str::to_owned),
        listed: whole_file || legacy.is_some(),
        legacy,
    })
}

/// Derives a `legacyKey`-style key from the structured name, ignoring mode axes (`MODE_SETS`).
/// Unsupported shapes give `None`. All non-mode fields are included, so distinct tokens do not
/// collide.
pub(super) fn structured_key(name: &serde_json::Map<String, Value>) -> Option<String> {
    let fields: BTreeMap<&str, &Value> = name
        .iter()
        .filter(|(field, _)| MODE_SETS.iter().all(|(mode, _, _)| *mode != field.as_str()))
        .map(|(field, value)| (field.as_str(), value))
        .collect();
    let text = |field: &str| fields.get(field).and_then(|value| value.as_str());
    let index = |field: &str| fields.get(field).and_then(|value| value.as_u64());
    let size = || text("size").and_then(size_word);
    let state = || -> Option<String> {
        let words: Option<Vec<&str>> = fields
            .get("state")?
            .as_array()?
            .iter()
            .map(Value::as_str)
            .collect();
        Some(words?.join("-"))
    };
    let property = text("property")?;
    let names: Vec<&str> = fields.keys().copied().collect();
    match (names.as_slice(), property) {
        (["property"], _) => Some(property.to_owned()),
        (["property", "scaleIndex"], _) => Some(format!("{property}-{}", index("scaleIndex")?)),
        (["icon", "property", "scaleIndex"], _) => Some(format!(
            "{}-icon-{property}-{}",
            text("icon")?,
            index("scaleIndex")?
        )),
        (["colorFamily", "property", "scaleIndex"], "color") => {
            Some(format!("{}-{}", text("colorFamily")?, index("scaleIndex")?))
        }
        (["colorFamily", "property"], "color") => text("colorFamily").map(str::to_owned),
        (["colorRole", "property", "scaleIndex"], "color") => Some(format!(
            "{}-color-{}",
            text("colorRole")?,
            index("scaleIndex")?
        )),
        (["from", "property", "scaleIndex", "to"], "space-between") => Some(format!(
            "{}-to-{}-{}",
            text("from")?,
            text("to")?,
            index("scaleIndex")?
        )),
        (["anatomy" | "object", "property"], _) => Some(format!(
            "{}-{property}",
            text("anatomy").or_else(|| text("object"))?
        )),
        (["anatomy", "property", "scaleIndex"], _) => Some(format!(
            "{}-{property}-{}",
            text("anatomy")?,
            index("scaleIndex")?
        )),
        (["anatomy", "property", "size"], _) => {
            Some(format!("{}-{property}-{}", text("anatomy")?, size()?))
        }
        (["property", "size", "structure"], _) => {
            Some(format!("{}-{property}-{}", text("structure")?, size()?))
        }
        (["anatomy", "property", "structure"], _) => Some(format!(
            "{}-{}-{property}",
            text("structure")?,
            text("anatomy")?
        )),
        (
            ["object", "property", "state", "variant"]
            | ["colorRole", "object", "property", "state"],
            _,
        ) => Some(format!(
            "{}-{}-{property}-{}",
            text("variant").or_else(|| text("colorRole"))?,
            text("object")?,
            state()?
        )),
        _ => None,
    }
}

pub(super) fn size_word(size: &str) -> Option<&'static str> {
    Some(match size {
        "xxxs" => "3x-small",
        "xxs" => "2x-small",
        "xs" => "extra-small",
        "s" => "small",
        "m" => "medium",
        "l" => "large",
        "xl" => "extra-large",
        "xxl" => "2x-large",
        "xxxl" => "3x-large",
        "xxxxl" => "4x-large",
        _ => return None,
    })
}
