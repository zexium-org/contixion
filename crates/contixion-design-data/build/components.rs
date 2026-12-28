//! `data/components/*.json` から、部品ごとの型を生成する。
//!
//! 生成物 (D-S3 b, c): `<Name>Options` と option 値の列挙体、`Default`、`validate` (error の制約。
//! 制約のない部品にも常に生成し、将来の制約追加で呼び出し側が変わらないようにする)、
//! `workflow-icon` 参照の option は文字列でなく `IconName` として生成する。
//! `<Name>State`、`<Name>Slot`、`<Name>Part`、`<NAME>_ACCESSIBILITY`、全部品の `REPORTS`。
//! 配列とオブジェクトの option は表現しない。`REPORTS` の `unsupported_options` に列挙する。
//! 宣言の不整合はビルドを失敗させるが、参照先のない `contains`、`part`、`presentIn` は除外する。

use std::fmt::Write as _;
use std::fs;
use std::mem;
use std::path::Path;

use serde_json::Value;

use super::{BuildResult, json_files, str_field};

#[path = "components/anatomy.rs"]
mod anatomy;
#[path = "components/condition.rs"]
mod condition;
#[path = "components/field.rs"]
mod field;
#[path = "components/generate.rs"]
mod generate;
#[path = "components/names.rs"]
mod names;
#[path = "components/options.rs"]
mod options;
#[path = "components/vocabulary.rs"]
mod vocabulary;

use anatomy::*;
use condition::*;
use field::*;
pub use generate::generate;
use names::*;
use options::*;
use vocabulary::*;
