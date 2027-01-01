//! Resolves the SDD dataset cascade into static arrays; any data inconsistency fails the build.
//!
//! Resolution (`cascade.md`): among rows matching the context, the most specific wins, ties in
//! document order. Aliases (`$ref`) follow uuid, then conceptId (most matching modes, lowest uuid).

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

/// Same order as the enums in `lib.rs`; the first axis is the most significant in context indices.
const MODE_SETS: [(&str, &[&str], &str); 3] = [
    ("colorScheme", &["light", "dark", "wireframe"], "light"),
    ("scale", &["desktop", "mobile"], "desktop"),
    ("contrast", &["regular", "high"], "regular"),
];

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
    /// Legacy-compatible key derived from the structured name, for `tokens/` rows without
    /// `legacyKey`.
    key: Option<String>,
    modes: [Option<String>; 3],
    value: Option<Value>,
    reference: Option<String>,
    /// All `tokens/` rows, plus `relationships/` rows with a `legacyKey`.
    listed: bool,
}

struct Index<'a> {
    by_uuid: HashMap<&'a str, usize>,
    by_concept: HashMap<&'a str, Vec<usize>>,
}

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
            "SDD submodule is missing: run `git submodule update --init` ({})",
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
