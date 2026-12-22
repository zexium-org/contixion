//! Git サブモジュール `third_party/spectrum-design-data` の SDD データセットを cascade 解決し、静的配列へ変換する。
//!
//! 部品宣言からの型の生成は `build/components.rs`。
//!
//! 処理: 取得元の検証 → モードセットの検証 → 行の読み込み → 成分 (同一トークンの行集合) の構築 →
//! モード文脈ごとの cascade 解決 → 値の変換 → 出力。データの不整合はビルドを失敗させる。
//!
//! 解決規則 (`cascade.md`): 文脈に合致する行のうち、既定値でないモードの設定数 (具体度) が最大の行が勝つ。
//! 同点は文書順 (相対パスの辞書順、配列順)。勝者が別名 (`$ref`) の場合は uuid、次に conceptId でたどる。
//! conceptId は文脈に合致し、一致するモード数が最大の行、同点は最小の uuid を選ぶ。

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

#[path = "build/components.rs"]
mod component_types;

type BuildResult<T> = Result<T, Box<dyn Error>>;

/// モードセット名、モード、既定値。`lib.rs` の列挙体と同じ順序。文脈の添字は先頭の軸が最上位。
const MODE_SETS: [(&str, &[&str], &str); 3] = [
    ("colorScheme", &["light", "dark", "wireframe"], "light"),
    ("scale", &["desktop", "mobile"], "desktop"),
    ("contrast", &["regular", "high"], "regular"),
];

/// 別名の連鎖の最大長。超過は未解決として扱う。
const MAX_ALIAS_DEPTH: usize = 16;

type Context = [&'static str; 3];

#[derive(Debug, Deserialize)]
struct Source {
    repository: String,
    release_tag: String,
    commit: String,
    spec_version: String,
    layout_revision: u64,
    cli_version: String,
    cli_sha256: String,
}

struct Row {
    uuid: String,
    concept: Option<String>,
    legacy: Option<String>,
    /// `legacyKey` を持たない `tokens/` の行について、構造化名から導く旧名互換のキー (`structured_key`)。
    key: Option<String>,
    modes: [Option<String>; 3],
    value: Option<Value>,
    reference: Option<String>,
    /// 出力対象。`tokens/` の全行と、`relationships/` のうち `legacyKey` を持つ行。
    listed: bool,
}

struct Index<'a> {
    by_uuid: HashMap<&'a str, usize>,
    by_concept: HashMap<&'a str, Vec<usize>>,
}

/// SDD データセットの位置 (Git サブモジュール内の `packages/design-data`)。crate 根からの相対パス。
const SDD_DIR: &str = "../../third_party/spectrum-design-data/packages/design-data";

fn main() -> BuildResult<()> {
    println!("cargo:rerun-if-changed=data/source.toml");
    for name in [
        "dataset.json",
        "mode-sets",
        "tokens",
        "relationships",
        "components",
    ] {
        println!("cargo:rerun-if-changed={SDD_DIR}/{name}");
    }
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let data = root.join(SDD_DIR);
    if !data.join("dataset.json").is_file() {
        return Err(format!(
            "SDD サブモジュールが未取得: `git submodule update --init` を実行する ({})",
            data.display()
        )
        .into());
    }
    let source: Source = toml::from_str(&fs::read_to_string(root.join("data/source.toml"))?)?;
    check_dataset(&data, &source)?;
    check_mode_sets(&data)?;

    let rows = load_rows(&data)?;
    let index = build_index(&rows)?;
    let components = build_components(&rows);
    let code = generate(&source, &rows, &index, &components);
    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(out_dir.join("design_data.rs"), code)?;
    fs::write(
        out_dir.join("components.rs"),
        component_types::generate(&data)?,
    )?;
    Ok(())
}

fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str()
}

fn json_files(dir: &Path) -> BuildResult<Vec<PathBuf>> {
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

fn check_dataset(data: &Path, source: &Source) -> BuildResult<()> {
    let dataset: Value = serde_json::from_str(&fs::read_to_string(data.join("dataset.json"))?)?;
    if str_field(&dataset, "specVersion") != Some(source.spec_version.as_str()) {
        return Err("dataset.json の specVersion が source.toml と一致しない".into());
    }
    if dataset.get("layoutRevision").and_then(Value::as_u64) != Some(source.layout_revision) {
        return Err("dataset.json の layoutRevision が source.toml と一致しない".into());
    }
    Ok(())
}

fn check_mode_sets(data: &Path) -> BuildResult<()> {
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

fn load_rows(data: &Path) -> BuildResult<Vec<Row>> {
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

fn parse_row(item: &Value, whole_file: bool) -> BuildResult<Row> {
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
fn structured_key(name: &serde_json::Map<String, Value>) -> Option<String> {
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
fn size_word(size: &str) -> Option<&'static str> {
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

fn build_index(rows: &[Row]) -> BuildResult<Index<'_>> {
    let mut by_uuid = HashMap::new();
    let mut by_concept: HashMap<&str, Vec<usize>> = HashMap::new();
    for (position, row) in rows.iter().enumerate() {
        if by_uuid.insert(row.uuid.as_str(), position).is_some() {
            return Err(format!("uuid が重複している: {}", row.uuid).into());
        }
        if let Some(concept) = &row.concept {
            by_concept
                .entry(concept.as_str())
                .or_default()
                .push(position);
        }
    }
    Ok(Index {
        by_uuid,
        by_concept,
    })
}

fn find(parent: &mut [usize], mut node: usize) -> usize {
    while let Some(&up) = parent.get(node) {
        if up == node {
            break;
        }
        let grand = parent.get(up).copied().unwrap_or(up);
        if let Some(slot) = parent.get_mut(node) {
            *slot = grand;
        }
        node = grand;
    }
    node
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let (root_a, root_b) = (find(parent, a), find(parent, b));
    if root_a != root_b
        && let Some(slot) = parent.get_mut(root_a.max(root_b))
    {
        *slot = root_a.min(root_b);
    }
}

/// 同じ conceptId、同じ `legacyKey`、または同じ構造化名のキーを持つ出力対象の行を 1 つのトークンにまとめる。
/// 成分は先頭の行の順に並び、各成分の行は文書順。
fn build_components(rows: &[Row]) -> Vec<Vec<usize>> {
    let mut parent: Vec<usize> = (0..rows.len()).collect();
    let mut first_by_concept: HashMap<&str, usize> = HashMap::new();
    let mut first_by_legacy: HashMap<&str, usize> = HashMap::new();
    let mut first_by_key: HashMap<&str, usize> = HashMap::new();
    for (position, row) in rows.iter().enumerate().filter(|(_, row)| row.listed) {
        for (first, key) in [
            (&mut first_by_concept, row.concept.as_deref()),
            (&mut first_by_legacy, row.legacy.as_deref()),
            (&mut first_by_key, row.key.as_deref()),
        ] {
            let Some(key) = key else { continue };
            match first.get(key).copied() {
                Some(other) => union(&mut parent, position, other),
                None => {
                    first.insert(key, position);
                }
            }
        }
    }
    let mut slot_of_root: HashMap<usize, usize> = HashMap::new();
    let mut components: Vec<Vec<usize>> = Vec::new();
    for (position, _) in rows.iter().enumerate().filter(|(_, row)| row.listed) {
        let root = find(&mut parent, position);
        let slot = *slot_of_root.entry(root).or_insert_with(|| {
            components.push(Vec::new());
            components.len() - 1
        });
        if let Some(members) = components.get_mut(slot) {
            members.push(position);
        }
    }
    components
}

fn matches(row: &Row, context: &Context) -> bool {
    row.modes
        .iter()
        .zip(context)
        .all(|(mode, wanted)| mode.as_deref().is_none_or(|m| m == *wanted))
}

/// 既定値でないモードを設定している数。
fn specificity(row: &Row) -> usize {
    row.modes
        .iter()
        .zip(MODE_SETS)
        .filter(|&(mode, (_, _, default))| mode.as_deref().is_some_and(|m| m != default))
        .count()
}

/// 文脈と同じモードを設定している数。
fn agreement(row: &Row, context: &Context) -> usize {
    row.modes
        .iter()
        .zip(context)
        .filter(|&(mode, wanted)| mode.as_deref() == Some(*wanted))
        .count()
}

fn select(rows: &[Row], members: &[usize], context: &Context) -> Option<usize> {
    let mut best: Option<(usize, usize)> = None;
    for &position in members {
        let Some(row) = rows.get(position).filter(|row| matches(row, context)) else {
            continue;
        };
        let score = specificity(row);
        if best.is_none_or(|(top, _)| score > top) {
            best = Some((score, position));
        }
    }
    best.map(|(_, position)| position)
}

fn literal<'a>(
    rows: &'a [Row],
    index: &Index<'_>,
    context: &Context,
    start: usize,
) -> Option<&'a Value> {
    let mut current = start;
    for _ in 0..MAX_ALIAS_DEPTH {
        let row = rows.get(current)?;
        if let Some(value) = &row.value {
            return Some(value);
        }
        let target = row.reference.as_deref()?;
        current = match index.by_uuid.get(target) {
            Some(&next) => next,
            None => index
                .by_concept
                .get(target)?
                .iter()
                .filter_map(|&position| {
                    rows.get(position)
                        .filter(|candidate| matches(candidate, context))
                        .map(|candidate| (position, candidate))
                })
                .max_by_key(|(_, candidate)| {
                    (
                        agreement(candidate, context),
                        Reverse(candidate.uuid.clone()),
                    )
                })
                .map(|(position, _)| position)?,
        };
    }
    None
}

fn contexts() -> Vec<Context> {
    let [(_, colors, _), (_, scales, _), (_, contrasts, _)] = MODE_SETS;
    colors
        .iter()
        .flat_map(|&color| {
            scales.iter().flat_map(move |&scale| {
                contrasts
                    .iter()
                    .map(move |&contrast| [color, scale, contrast])
            })
        })
        .collect()
}

fn simple_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn generate(source: &Source, rows: &[Row], index: &Index<'_>, components: &[Vec<usize>]) -> String {
    let contexts = contexts();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// AUTO-GENERATED by build.rs from {} {} ({})",
        source.repository, source.release_tag, source.commit
    );
    let _ = writeln!(
        out,
        "// design-data-cli {} sha256 {}",
        source.cli_version, source.cli_sha256
    );
    out.push_str("// DO NOT EDIT\n\n");
    let _ = writeln!(out, "pub const TOKEN_COUNT: usize = {};", components.len());
    let _ = writeln!(
        out,
        "pub const CONTEXT_COUNT: usize = {};\n",
        contexts.len()
    );
    let _ = writeln!(
        out,
        "pub static VALUES: [[Option<TokenValue>; {}]; {}] = [",
        contexts.len(),
        components.len()
    );
    for members in components {
        let cells: Vec<String> = contexts
            .iter()
            .map(|context| {
                let text = select(rows, members, context)
                    .and_then(|winner| literal(rows, index, context, winner))
                    .and_then(simple_text);
                value_expr(text.as_deref())
            })
            .collect();
        let _ = writeln!(out, "    [{}],", cells.join(", "));
    }
    out.push_str("];\n\n");

    let mut component_of: HashMap<usize, usize> = HashMap::new();
    for (slot, members) in components.iter().enumerate() {
        for &position in members {
            component_of.insert(position, slot);
        }
    }
    let mut uuids: BTreeMap<&str, usize> = BTreeMap::new();
    let mut legacy_keys: BTreeMap<&str, usize> = BTreeMap::new();
    let mut structured_keys: BTreeMap<&str, usize> = BTreeMap::new();
    for (position, row) in rows.iter().enumerate() {
        let Some(&slot) = component_of.get(&position) else {
            continue;
        };
        uuids.insert(row.uuid.as_str(), slot);
        if let Some(key) = row.legacy.as_deref() {
            legacy_keys.insert(key, slot);
        }
        if let Some(key) = row.key.as_deref() {
            structured_keys.insert(key, slot);
        }
    }
    push_table(&mut out, "UUIDS", &uuids);
    push_table(&mut out, "LEGACY_KEYS", &legacy_keys);
    push_table(&mut out, "STRUCTURED_KEYS", &structured_keys);
    out
}

fn push_table(out: &mut String, name: &str, table: &BTreeMap<&str, usize>) {
    let _ = writeln!(out, "pub static {name}: [(&str, u32); {}] = [", table.len());
    for (key, slot) in table {
        let _ = writeln!(out, "    ({key:?}, {slot}),");
    }
    out.push_str("];\n\n");
}

/// 解決済みの値文字列を `TokenValue` の式へ変換する。
fn value_expr(text: Option<&str>) -> String {
    let Some(text) = text.filter(|text| !text.is_empty() && *text != "null") else {
        return "None".to_owned();
    };

    if let Some(inner) = text
        .strip_prefix("rgb(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<u8> = inner
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if let [red, green, blue] = parts[..] {
            return format!("Some(TokenValue::Color({red}, {green}, {blue}, 255))");
        }
    }

    if let Some(inner) = text
        .strip_prefix("rgba(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').collect();
        if let [red, green, blue, alpha] = parts[..] {
            let red: u8 = red.trim().parse().unwrap_or(0);
            let green: u8 = green.trim().parse().unwrap_or(0);
            let blue: u8 = blue.trim().parse().unwrap_or(0);
            let alpha = alpha_to_u8(alpha.trim().parse().unwrap_or(1.0));
            return format!("Some(TokenValue::Color({red}, {green}, {blue}, {alpha}))");
        }
    }

    for (suffix, kind) in [("px", "Length"), ("em", "Length"), ("%", "Number")] {
        if let Some(number) = text.strip_suffix(suffix)
            && let Ok(value) = number.parse::<f32>()
        {
            return format!("Some(TokenValue::{kind}({}))", fmt_f32(value));
        }
    }

    if let Ok(value) = text.parse::<f32>() {
        return format!("Some(TokenValue::Number({}))", fmt_f32(value));
    }

    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("Some(TokenValue::Text(\"{escaped}\"))")
}

/// 0.0..=1.0 の不透明度を 0..=255 へ変換する。`clamp` 後の値は `u8` の範囲内。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamp(0.0, 255.0) 後の値は u8 の範囲内"
)]
fn alpha_to_u8(alpha: f32) -> u8 {
    (alpha * 255.0).round().clamp(0.0, 255.0) as u8
}

/// f32 を Rust リテラルへ変換する。小数部は 3 桁ごとに `_` で区切る。
fn fmt_f32(value: f32) -> String {
    let text = value.to_string();
    let Some((integer, fraction)) = text.split_once('.') else {
        return format!("{text}.0");
    };
    let digits: Vec<char> = fraction.chars().collect();
    let groups: Vec<String> = digits
        .chunks(3)
        .map(|chunk| chunk.iter().collect())
        .collect();
    format!("{integer}.{}", groups.join("_"))
}
