use std::{fs, path::{Path, PathBuf}};

use anyhow::{Context, Result, bail};
use harmony_core::{TemplateManifest, load_manifest, model::TemplateBootstrap};

#[derive(Debug, Clone)]
pub struct TemplateSummary {
    pub manifest: TemplateManifest,
    pub path: PathBuf,
}

impl TemplateSummary {
    pub fn bootstrap_kind(&self) -> Option<&'static str> {
        match self.manifest.bootstrap.as_ref() {
            Some(TemplateBootstrap::SpringInitializr(_)) => Some("spring-initializr"),
            Some(TemplateBootstrap::Command(_)) => Some("command"),
            None => None,
        }
    }
}

pub fn resolve_template(template_ref: Option<&str>, interactive: bool) -> Result<TemplateSummary> {
    match template_ref {
        Some(reference) => resolve_template_path(reference),
        None if interactive => crate::prompt::select_template(&list_local_templates()?),
        None => bail!("missing --template (or use --interactive to pick one)"),
    }
}

pub fn list_local_templates() -> Result<Vec<TemplateSummary>> {
    let templates_dir = Path::new("templates");
    if !templates_dir.exists() {
        return Ok(Vec::new());
    }

    let mut templates = Vec::new();
    for entry in fs::read_dir(templates_dir)? {
        let path = entry?.path();
        if !path.is_dir() || !path.join("template.json").exists() {
            continue;
        }

        templates.push(TemplateSummary {
            manifest: load_manifest(&path)?,
            path,
        });
    }

    templates.sort_by(|left, right| left.manifest.id.cmp(&right.manifest.id));
    Ok(templates)
}

pub fn resolve_template_path(template_ref: &str) -> Result<TemplateSummary> {
    let as_path = PathBuf::from(template_ref);
    if as_path.exists() {
        return Ok(TemplateSummary {
            manifest: load_manifest(&as_path)?,
            path: as_path,
        });
    }

    let direct_local = Path::new("templates").join(template_ref);
    if direct_local.exists() {
        return Ok(TemplateSummary {
            manifest: load_manifest(&direct_local)?,
            path: direct_local,
        });
    }

    list_local_templates()?
        .into_iter()
        .find(|template| {
            template.manifest.id == template_ref || template.manifest.name == template_ref
        })
        .with_context(|| format!("template `{template_ref}` was not found as a path or local template id"))
}
