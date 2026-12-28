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

use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::Value;

#[path = "build/components.rs"]
mod component_types;

#[path = "build/cascade.rs"]
mod cascade;
#[path = "build/generate.rs"]
mod generate;
#[path = "build/load.rs"]
mod load;

use cascade::*;
use generate::*;
use load::*;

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
