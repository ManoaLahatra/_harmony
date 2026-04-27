use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum HarmonyError {
    #[error("template manifest not found at {0}")]
    MissingManifest(PathBuf),
    #[error("template files directory not found at {0}")]
    MissingFilesDirectory(PathBuf),
    #[error("failed to parse template manifest: {0}")]
    InvalidManifest(#[from] serde_json::Error),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("directory walk error: {0}")]
    Walkdir(#[from] walkdir::Error),
    #[error("required variable `{0}` is missing")]
    MissingVariable(String),
    #[error("variable `{name}` has invalid type `{actual}`, expected `{expected}`")]
    VariableType { name: String, expected: String, actual: String },
    #[error("variable `{name}` failed validation against regex `{pattern}`")]
    VariableValidation { name: String, pattern: String },
    #[error("variable `{name}` must be one of {choices}")]
    VariableChoice { name: String, choices: String },
    #[error("refusing to overwrite existing file without force: {0}")]
    OverwriteDenied(PathBuf),
    #[error("variables payload must be a JSON object")]
    VariablesMustBeObject,
    #[error("template file is not valid UTF-8: {0}")]
    NonUtf8Template(PathBuf),
    #[error("template rendering failed: {0}")]
    Tera(#[from] tera::Error),
}
