//! Generates per-component types from `data/components/*.json` (D-S3 b, c).
//!
//! Array and object options are not represented; see `unsupported_options` in `REPORTS`.
//! Dangling `contains`, `part` and `presentIn` references are ignored.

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
