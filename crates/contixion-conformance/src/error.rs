//! 準拠検査の失敗。

use std::io;
use std::path::PathBuf;

/// 仕様表・版数ファイルの読み込み失敗と、検査結果の不合格。
#[derive(Debug, thiserror::Error)]
pub enum ConformanceError {
    #[error("ファイルの読み込み失敗: {}: {source}", .path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("ファイルのパース失敗: {}: {source}", .path.display())]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("JSON のパース失敗: {}: {source}", .path.display())]
    ParseJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("`spec_version` が文字列として存在しない: {}", .path.display())]
    MissingVersion { path: PathBuf },
    #[error("版数が `.` 区切りの非負整数でない: {0}")]
    InvalidVersion(String),
    #[error("{}", dimension_message(.spec, .failures))]
    Dimensions {
        spec: PathBuf,
        failures: Vec<String>,
    },
    #[error("cases ファイル {} に derived 項目 `{}` が残存しています (SD3 違反)", .path.display(), .field)]
    DerivedViolation { path: PathBuf, field: String },
}

fn dimension_message(spec: &std::path::Path, failures: &[String]) -> String {
    let mut message = format!(
        "spec {:?} で {} 件の寸法テストが失敗しました:",
        spec.display(),
        failures.len()
    );
    for failure in failures {
        message.push_str("\n  - ");
        message.push_str(failure);
    }
    message
}
