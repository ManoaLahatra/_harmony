mod java_properties;
#[cfg(test)]
mod tests;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use harmony_core::{
    GenerationPlan, PlannedFile,
    model::TemplateOverlay,
};
use serde_json::{Map, Value};

pub fn resolve_overlays(
    overlays: &[TemplateOverlay],
    values: &Map<String, Value>,
) -> Result<Vec<TemplateOverlay>> {
    overlays
        .iter()
        .map(|overlay| {
            Ok(TemplateOverlay {
                path: render_string(&overlay.path, values)?,
                strategy: overlay.strategy.clone(),
                source: overlay.source.as_deref().map(|source| render_string(source, values)).transpose()?,
            })
        })
        .collect()
}

pub fn apply_overlays(overlays: &[TemplateOverlay], plan: &GenerationPlan, output_root: &Path) -> Result<GenerationPlan> {
    let filtered = filter_plan(overlays, plan);
    if overlays.is_empty() {
        return Ok(filtered);
    }

    let overlay_files = build_file_index(&plan.files);
    for rule in overlays {
        apply_overlay(rule, &overlay_files, output_root)?;
    }
    Ok(filtered)
}

pub fn filter_plan(overlays: &[TemplateOverlay], plan: &GenerationPlan) -> GenerationPlan {
    if overlays.is_empty() {
        return plan.clone();
    }

    let overlay_targets = overlays.iter().map(|rule| PathBuf::from(&rule.path)).collect::<BTreeSet<_>>();
    let files = plan.files.iter().filter(|file| !overlay_targets.contains(&file.relative_output)).cloned().collect();
    GenerationPlan { manifest: plan.manifest.clone(), files }
}

fn apply_overlay(rule: &TemplateOverlay, files: &BTreeMap<PathBuf, &PlannedFile>, output_root: &Path) -> Result<()> {
    let source = rule.source.as_deref().unwrap_or(&rule.path);
    let target = output_root.join(&rule.path);
    let contents = files
        .get(&PathBuf::from(source))
        .map(|file| file.contents.as_str())
        .with_context(|| format!("missing overlay source `{source}` for target `{}`", rule.path))?;

    match rule.strategy.as_str() {
        "skip" => Ok(()),
        "preserve-existing" => preserve_existing(&target, contents),
        "java-properties-merge" => java_properties::merge(&target, contents),
        other => bail!("unsupported overlay strategy `{other}` for `{}`", rule.path),
    }
}

fn preserve_existing(target: &Path, contents: &str) -> Result<()> {
    if target.exists() {
        return Ok(());
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target, contents)?;
    Ok(())
}

fn build_file_index(files: &[PlannedFile]) -> BTreeMap<PathBuf, &PlannedFile> {
    files.iter().map(|file| (file.relative_output.clone(), file)).collect()
}

fn render_string(input: &str, values: &Map<String, Value>) -> Result<String> {
    let mut context = tera::Context::new();
    for (key, value) in values {
        context.insert(key, value);
    }
    Ok(tera::Tera::one_off(input, &context, false)?)
}
