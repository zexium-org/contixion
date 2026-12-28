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
        return Err("dataset.json の specVersion が source.toml と一致しない".into());
    }
    if dataset.get("layoutRevision").and_then(Value::as_u64) != Some(source.layout_revision) {
        return Err("dataset.json の layoutRevision が source.toml と一致しない".into());
    }
    Ok(())
}

pub(super) fn check_mode_sets(data: &Path) -> BuildResult<()> {
    let mut found: HashMap<String, (Vec<String>, String)> = HashMap::new();
    for path in json_files(&data.join("mode-sets"))? {
        let set: Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
        let name =
            str_field(&set, "name").ok_or_else(|| format!("{}: name がない", path.display()))?;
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
            .ok_or_else(|| format!("mode-sets に {name} がない"))?;
        let same_modes = found_modes
            .iter()
            .map(String::as_str)
            .eq(modes.iter().copied());
        if !same_modes || found_default != default {
            return Err(format!("mode-sets の {name} が lib.rs の列挙体と一致しない").into());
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
    let uuid = str_field(item, "uuid").ok_or("uuid がない")?.to_owned();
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

/// 構造化名から旧名 (`legacyKey`) と同形式のキーを導く。モード軸 (`MODE_SETS`) の項目は除く。
///
/// 対応する形は下記のみで、他は `None`。モード軸以外の全項目をキーに含めるため、異なるトークンは衝突しない。
/// - `{property}` → `property`
/// - `{property, scaleIndex}` → `property-index`
/// - `{icon, property, scaleIndex}` → `icon-icon-property-index`
/// - `{colorFamily, property: color, scaleIndex}` → `family-index`、`scaleIndex` なしは `family`
/// - `{colorRole, property: color, scaleIndex}` → `role-color-index`
/// - `{from, property: space-between, scaleIndex, to}` → `from-to-to-index`
/// - `{anatomy | object, property}` → `anatomy-property`
/// - `{anatomy, property, size}` → `anatomy-property-size` (`size` は `size_word`)
/// - `{anatomy, property, scaleIndex}` → `anatomy-property-index`
/// - `{structure, property, size}` → `structure-property-size`
/// - `{structure, anatomy, property}` → `structure-anatomy-property`
/// - `{variant | colorRole, object, property, state}` → `variant-object-property-state` (`state` は `-` で連結)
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

/// `size` の略称から、旧名の語を返す。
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
