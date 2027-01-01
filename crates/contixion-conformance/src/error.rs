use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ConformanceError {
    #[error("failed to read file: {}: {source}", .path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("failed to parse file: {}: {source}", .path.display())]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("failed to parse JSON: {}: {source}", .path.display())]
    ParseJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("`spec_version` is not present as a string: {}", .path.display())]
    MissingVersion { path: PathBuf },
    #[error("version is not dot-separated non-negative integers: {0}")]
    InvalidVersion(String),
    #[error("{}", dimension_message(.spec, .failures))]
    Dimensions {
        spec: PathBuf,
        failures: Vec<String>,
    },
    #[error("cases file {} still has the derived section `{}` (SD3 violation)", .path.display(), .field)]
    DerivedViolation { path: PathBuf, field: String },
}

fn dimension_message(spec: &std::path::Path, failures: &[String]) -> String {
    let mut message = format!(
        "spec {:?}: {} dimension tests failed:",
        spec.display(),
        failures.len()
    );
    for failure in failures {
        message.push_str("\n  - ");
        message.push_str(failure);
    }
    message
}
