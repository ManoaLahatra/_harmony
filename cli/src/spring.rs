use std::{
    fs,
    io::{Cursor, Read, Write},
    path::Path,
};

use anyhow::{Context, Result, bail};
use harmony_core::model::TemplateUpstream;
use reqwest::blocking::Client;
use serde_json::{Map, Value};
use zip::ZipArchive;

pub fn fetch_upstream_project(upstream: &TemplateUpstream, values: &Map<String, Value>, output: &Path, force: bool) -> Result<()> {
    ensure_output_ready(output, force)?;
    let url = build_initializr_url(upstream, values)?;
    let response = Client::builder().build()?.get(url).header("User-Agent", "harmony/0.1.0").send()?.error_for_status()?;
    let bytes = response.bytes()?;
    extract_zip(bytes.as_ref(), output, force)
}

fn build_initializr_url(upstream: &TemplateUpstream, values: &Map<String, Value>) -> Result<reqwest::Url> {
    if upstream.kind != "spring-initializr" {
        bail!("unsupported upstream kind `{}`", upstream.kind);
    }

    let base_url = upstream.base_url.clone().unwrap_or_else(|| "https://start.spring.io".to_string());
    let mut url = reqwest::Url::parse(&format!("{}/starter.zip", base_url.trim_end_matches('/')))?;
    let dependencies = collect_dependencies(upstream, values);
    let coordinates = [
        lookup_var(values, "group_id"),
        lookup_var(values, "artifact_id"),
        lookup_var(values, "project_name"),
        lookup_var(values, "package_name"),
        lookup_var(values, "java_version"),
        lookup_var(values, "spring_boot_version"),
    ];
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("type", upstream.project_type.as_deref().unwrap_or("maven-project"));
        query.append_pair("language", upstream.language.as_deref().unwrap_or("java"));
        query.append_pair("packaging", upstream.packaging.as_deref().unwrap_or("jar"));
        for (key, value) in coordinates.into_iter().flatten() {
            query.append_pair(key, &value);
        }
        if !dependencies.is_empty() {
            query.append_pair("dependencies", &dependencies.join(","));
        }
    }
    Ok(url)
}

fn collect_dependencies(upstream: &TemplateUpstream, values: &Map<String, Value>) -> Vec<String> {
    let mut dependencies = upstream.dependencies.clone();
    for rule in &upstream.conditional_dependencies {
        if values.get(&rule.variable).is_some_and(|value| value == &rule.equals) {
            dependencies.push(rule.dependency.clone());
        }
    }
    dependencies.sort();
    dependencies.dedup();
    dependencies
}

fn lookup_var(values: &Map<String, Value>, var_name: &str) -> Option<(&'static str, String)> {
    let key = match var_name {
        "group_id" => "groupId",
        "artifact_id" => "artifactId",
        "project_name" => "name",
        "package_name" => "packageName",
        "java_version" => "javaVersion",
        "spring_boot_version" => "bootVersion",
        _ => return None,
    };

    values.get(var_name).map(|value| match value {
        Value::String(inner) => (key, inner.clone()),
        _ => (key, value.to_string()),
    })
}

fn ensure_output_ready(output: &Path, force: bool) -> Result<()> {
    if output.exists() && output.read_dir()?.next().is_some() && !force {
        bail!("output directory is not empty; use --force to allow upstream extraction");
    }
    fs::create_dir_all(output)?;
    Ok(())
}

fn extract_zip(bytes: &[u8], output: &Path, force: bool) -> Result<()> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).context("failed to read downloaded Spring project zip")?;
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let Some(relative) = file.enclosed_name().map(|path| path.to_path_buf()) else { continue };
        let target = output.join(relative);
        if file.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if target.exists() && !force {
            bail!("refusing to overwrite upstream file {}", target.display());
        }
        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;
        let mut handle = fs::File::create(&target)?;
        handle.write_all(&contents)?;
    }
    Ok(())
}
