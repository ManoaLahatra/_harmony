use std::{
    fs,
    io::{Cursor, Read, Write},
    path::Path,
};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use reqwest::blocking::Client;
use serde_json::{Map, Value};
use zip::ZipArchive;

use super::context::{BootstrapPlan, SpringInitializrPlan};

#[derive(Debug, Clone, Deserialize)]
pub struct SpringInitializrBootstrap {
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub project_type: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub packaging: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub conditional_dependencies: Vec<ConditionalDependency>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConditionalDependency {
    pub variable: String,
    pub equals: Value,
    pub dependency: String,
}

pub fn plan(
    config: &SpringInitializrBootstrap,
    values: &Map<String, Value>,
    output: &Path,
) -> Result<BootstrapPlan> {
    let url = build_url(config, values)?;
    Ok(BootstrapPlan::SpringInitializr(SpringInitializrPlan {
        url: url.to_string(),
        output_dir: output.to_path_buf(),
    }))
}

pub fn execute(plan: &SpringInitializrPlan, force: bool) -> Result<()> {
    ensure_output_ready(&plan.output_dir, force)?;
    let response = Client::builder()
        .build()?
        .get(&plan.url)
        .header("User-Agent", "harmony/0.1.0")
        .send()?
        .error_for_status()?;
    let bytes = response.bytes()?;
    extract_zip(bytes.as_ref(), &plan.output_dir, force)
}

fn build_url(config: &SpringInitializrBootstrap, values: &Map<String, Value>) -> Result<reqwest::Url> {
    let base_url = config
        .base_url
        .clone()
        .unwrap_or_else(|| "https://start.spring.io".to_string());
    let mut url = reqwest::Url::parse(&format!("{}/starter.zip", base_url.trim_end_matches('/')))?;
    let dependencies = collect_dependencies(config, values);
    let coordinates = [
        lookup(values, "groupId", "group_id"),
        lookup(values, "artifactId", "artifact_id"),
        lookup(values, "name", "project_name"),
        lookup(values, "packageName", "package_name"),
        lookup(values, "javaVersion", "java_version"),
        lookup(values, "bootVersion", "spring_boot_version"),
    ];

    {
        let mut query = url.query_pairs_mut();
        query.append_pair("type", config.project_type.as_deref().unwrap_or("maven-project"));
        query.append_pair("language", config.language.as_deref().unwrap_or("java"));
        query.append_pair("packaging", config.packaging.as_deref().unwrap_or("jar"));
        for (key, value) in coordinates.into_iter().flatten() {
            query.append_pair(key, &value);
        }
        if !dependencies.is_empty() {
            query.append_pair("dependencies", &dependencies.join(","));
        }
    }

    Ok(url)
}

fn collect_dependencies(config: &SpringInitializrBootstrap, values: &Map<String, Value>) -> Vec<String> {
    let mut dependencies = config.dependencies.clone();
    for rule in &config.conditional_dependencies {
        if values.get(&rule.variable).is_some_and(|value| value == &rule.equals) {
            dependencies.push(rule.dependency.clone());
        }
    }
    dependencies.sort();
    dependencies.dedup();
    dependencies
}

fn lookup(values: &Map<String, Value>, key: &'static str, var_name: &str) -> Option<(&'static str, String)> {
    values.get(var_name).map(|value| match value {
        Value::String(inner) => (key, inner.clone()),
        _ => (key, value.to_string()),
    })
}

fn ensure_output_ready(output: &Path, force: bool) -> Result<()> {
    if output.exists() && output.read_dir()?.next().is_some() && !force {
        bail!("output directory is not empty; use --force to allow bootstrap extraction");
    }
    fs::create_dir_all(output)?;
    Ok(())
}

fn extract_zip(bytes: &[u8], output: &Path, force: bool) -> Result<()> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .context("failed to read downloaded Spring project zip")?;
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let Some(relative) = file.enclosed_name().map(|path| path.to_path_buf()) else {
            continue;
        };
        let target = output.join(relative);
        if file.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if target.exists() && !force {
            bail!("refusing to overwrite bootstrap file {}", target.display());
        }
        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;
        let mut handle = fs::File::create(&target)?;
        handle.write_all(&contents)?;
    }
    Ok(())
}
