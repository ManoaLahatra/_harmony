use std::{
    fs,
    path::{Path, PathBuf},
};

use tera::{Context, Tera};
use walkdir::WalkDir;

use crate::{
    HarmonyError,
    manifest::{load_manifest, normalize_variables},
    model::TemplateManifest,
    validation::validate_variables_map,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteAction {
    Create,
    Overwrite,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    pub source: PathBuf,
    pub relative_output: PathBuf,
    pub absolute_output: PathBuf,
    pub contents: String,
    pub action: WriteAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationPlan {
    pub manifest: TemplateManifest,
    pub files: Vec<PlannedFile>,
}

pub fn plan_generation(
    template_root: &Path,
    output_root: &Path,
    variables: serde_json::Value,
    force: bool,
) -> Result<GenerationPlan, HarmonyError> {
    let files_root = template_root.join("files");
    if !files_root.is_dir() {
        return Err(HarmonyError::MissingFilesDirectory(files_root));
    }

    let manifest = load_manifest(template_root)?;
    let normalized_vars = normalize_variables(variables)?;
    validate_variables_map(&manifest.variables, &normalized_vars)?;
    let context = build_context(&normalized_vars);
    let (tera, template_files) = load_templates(&files_root)?;

    let files = template_files
        .into_iter()
        .filter_map(|(source, template_name)| {
            plan_file(&tera, &context, output_root, source, template_name, force).transpose()
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(GenerationPlan { manifest, files })
}

pub fn apply_plan(plan: &GenerationPlan) -> Result<(), HarmonyError> {
    for file in &plan.files {
        if let Some(parent) = file.absolute_output.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&file.absolute_output, &file.contents)?;
    }
    Ok(())
}

fn build_context(variables: &std::collections::BTreeMap<String, serde_json::Value>) -> Context {
    let mut context = Context::new();
    for (key, value) in variables {
        context.insert(key, value);
    }
    context
}

fn load_templates(files_root: &Path) -> Result<(Tera, Vec<(PathBuf, String)>), HarmonyError> {
    let mut tera = Tera::default();
    let mut template_files = Vec::new();

    for entry in WalkDir::new(files_root) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.into_path();
        let relative = path.strip_prefix(files_root).expect("template file under files root");
        let template_name = path_to_template_string(relative);
        let contents = fs::read_to_string(&path).map_err(|_| HarmonyError::NonUtf8Template(path.clone()))?;
        tera.add_raw_template(&template_name, &contents)?;
        template_files.push((path, template_name));
    }

    template_files.sort_by(|(_, left), (_, right)| left.cmp(right));
    Ok((tera, template_files))
}

fn plan_file(
    tera: &Tera,
    context: &Context,
    output_root: &Path,
    source: PathBuf,
    template_name: String,
    force: bool,
) -> Result<Option<PlannedFile>, HarmonyError> {
    let relative = Tera::one_off(&template_name, context, false)?;
    if relative.trim().is_empty() {
        return Ok(None);
    }

    let contents = tera.render(&template_name, context)?;
    if contents.trim().is_empty() {
        return Ok(None);
    }

    let relative_output = PathBuf::from(relative);
    let absolute_output = output_root.join(&relative_output);
    let action = resolve_action(&absolute_output, force)?;

    Ok(Some(PlannedFile {
        source,
        relative_output,
        absolute_output,
        contents,
        action,
    }))
}

fn resolve_action(path: &Path, force: bool) -> Result<WriteAction, HarmonyError> {
    if path.exists() && !force {
        return Err(HarmonyError::OverwriteDenied(path.to_path_buf()));
    }
    Ok(if path.exists() { WriteAction::Overwrite } else { WriteAction::Create })
}

fn path_to_template_string(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
