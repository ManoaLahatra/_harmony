use std::{fs, path::{Path, PathBuf}, process::Command};

use anyhow::{Context, Result, bail};
use colored::Colorize;
use harmony_core::{TemplateManifest, load_manifest};
use tempfile::TempDir;

#[derive(Debug)]
pub struct TemplateSummary {
    pub manifest: TemplateManifest,
    pub path: PathBuf,
    // We keep the TempDir here if it's a remote template so it's not deleted
    // until the TemplateSummary is dropped at the end of the program.
    pub _temp_dir: Option<TempDir>,
}

impl TemplateSummary {
    pub fn bootstrap_kind(&self) -> Option<&'static str> {
        self.manifest.bootstrap.as_ref().and_then(|bootstrap| match bootstrap.kind.as_str() {
            "spring-initializr" => Some("spring-initializr"),
            "command" => Some("command"),
            _ => None,
        })
    }
}

pub fn resolve_template(template_ref: Option<&str>, interactive: bool) -> Result<TemplateSummary> {
    match template_ref {
        Some(reference) => resolve_template_path(reference),
        None if interactive => {
            let templates = list_local_templates()?;
            let selected = crate::prompt::select_template(&templates)?;
            Ok(selected)
        }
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
            _temp_dir: None,
        });
    }

    templates.sort_by(|left, right| left.manifest.id.cmp(&right.manifest.id));
    Ok(templates)
}

pub fn resolve_template_path(template_ref: &str) -> Result<TemplateSummary> {
    if is_remote_reference(template_ref) {
        return resolve_remote_template(template_ref);
    }

    let as_path = PathBuf::from(template_ref);
    if as_path.exists() {
        return Ok(TemplateSummary {
            manifest: load_manifest(&as_path)?,
            path: as_path,
            _temp_dir: None,
        });
    }

    let direct_local = Path::new("templates").join(template_ref);
    if direct_local.exists() {
        return Ok(TemplateSummary {
            manifest: load_manifest(&direct_local)?,
            path: direct_local,
            _temp_dir: None,
        });
    }

    list_local_templates()?
        .into_iter()
        .find(|template| {
            template.manifest.id == template_ref || template.manifest.name == template_ref
        })
        .with_context(|| format!("template `{template_ref}` was not found as a path, remote URL, or local template id"))
}

fn is_remote_reference(reference: &str) -> bool {
    reference.starts_with("http://") || 
    reference.starts_with("https://") || 
    reference.starts_with("git@")
}

fn resolve_remote_template(url: &str) -> Result<TemplateSummary> {
    println!("{} cloning remote template from {}...", "⠿".bright_blue(), url.dimmed());
    
    let temp_dir = tempfile::tempdir().context("failed to create temporary directory for template")?;
    clone_template(url, temp_dir.path())?;
    
    let manifest = load_manifest(temp_dir.path())
        .context("cloned repository does not contain a valid template.json at the root")?;
        
    Ok(TemplateSummary {
        manifest,
        path: temp_dir.path().to_path_buf(),
        _temp_dir: Some(temp_dir),
    })
}

fn clone_template(url: &str, target: &Path) -> Result<()> {
    let status = Command::new("git")
        .args(["clone", "--depth", "1", url, "."])
        .current_dir(target)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .context("failed to execute git clone. Is git installed and in your PATH?")?;

    if !status.success() {
        bail!("git clone failed for `{url}`");
    }
    
    Ok(())
}
