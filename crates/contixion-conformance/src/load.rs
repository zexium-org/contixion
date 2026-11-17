//! TOML ファイルの読み込み。

use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

use crate::error::ConformanceError;

pub fn read_toml<T: DeserializeOwned>(path: &Path) -> Result<T, ConformanceError> {
    let text = fs::read_to_string(path).map_err(|source| ConformanceError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    toml::from_str(&text).map_err(|source| ConformanceError::Parse {
        path: path.to_path_buf(),
        source,
    })
}
