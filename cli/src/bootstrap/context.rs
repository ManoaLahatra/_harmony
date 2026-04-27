use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapPlan {
    SpringInitializr(SpringInitializrPlan),
    Command(CommandPlan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpringInitializrPlan {
    pub url: String,
    pub output_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPlan {
    pub program: String,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub environment: Vec<(String, String)>,
    pub output_dir: PathBuf,
}

pub fn render_template(input: &str, values: &Map<String, Value>, output: &Path) -> Result<String> {
    let context = build_context(values, output);
    Ok(tera::Tera::one_off(input, &context, false)?)
}

fn build_context(values: &Map<String, Value>, output: &Path) -> tera::Context {
    let mut context = tera::Context::new();
    for (key, value) in values {
        context.insert(key, value);
    }

    let output_name = output
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let output_parent = output
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_string_lossy()
        .to_string();

    context.insert("output_dir", &output.to_string_lossy().to_string());
    context.insert("output_name", &output_name);
    context.insert("output_parent", &output_parent);
    context
}
