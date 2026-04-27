use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use regex::Regex;
use serde_json::Value;
use walkdir::WalkDir;

use crate::{
    HarmonyError,
    model::{TemplateManifest, VariableDefinition},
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
    variables: Value,
    force: bool,
) -> Result<GenerationPlan, HarmonyError> {
    let manifest_path = template_root.join("template.json");
    let files_root = template_root.join("files");

    if !manifest_path.exists() {
        return Err(HarmonyError::MissingManifest(manifest_path));
    }
    if !files_root.is_dir() {
        return Err(HarmonyError::MissingFilesDirectory(files_root));
    }

    let manifest: TemplateManifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
    let variables = normalize_variables(variables)?;
    validate_variables(&manifest.variables, &variables)?;

    let mut template_files = Vec::new();
    for entry in WalkDir::new(&files_root) {
        let entry = entry?;
        if entry.file_type().is_file() {
            template_files.push(entry.into_path());
        }
    }

    template_files.sort_by(|left, right| {
        let left_rel = left
            .strip_prefix(&files_root)
            .map(path_to_template_string)
            .unwrap_or_default();
        let right_rel = right
            .strip_prefix(&files_root)
            .map(path_to_template_string)
            .unwrap_or_default();
        left_rel.cmp(&right_rel)
    });

    let mut planned_files = Vec::with_capacity(template_files.len());
    for source in template_files {
        let relative_template = source
            .strip_prefix(&files_root)
            .expect("walked file must be under files root");
        let rendered_relative = render_template(&path_to_template_string(relative_template), &variables)?;
        let relative_output = PathBuf::from(rendered_relative);
        let absolute_output = output_root.join(&relative_output);

        let bytes = fs::read(&source)?;
        let contents = String::from_utf8(bytes).map_err(|_| HarmonyError::NonUtf8Template(source.clone()))?;
        let rendered_contents = render_template(&contents, &variables)?;

        let action = if absolute_output.exists() {
            if !force {
                return Err(HarmonyError::OverwriteDenied(absolute_output));
            }
            WriteAction::Overwrite
        } else {
            WriteAction::Create
        };

        planned_files.push(PlannedFile {
            source,
            relative_output,
            absolute_output,
            contents: rendered_contents,
            action,
        });
    }

    Ok(GenerationPlan {
        manifest,
        files: planned_files,
    })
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

fn normalize_variables(value: Value) -> Result<BTreeMap<String, Value>, HarmonyError> {
    let object = match value {
        Value::Object(map) => map,
        _ => return Err(HarmonyError::VariablesMustBeObject),
    };

    Ok(object.into_iter().collect())
}

fn validate_variables(
    definitions: &[VariableDefinition],
    variables: &BTreeMap<String, Value>,
) -> Result<(), HarmonyError> {
    for definition in definitions {
        if definition.required && !variables.contains_key(&definition.name) {
            return Err(HarmonyError::MissingVariable(definition.name.clone()));
        }

        if let Some(pattern) = &definition.regex
            && let Some(Value::String(value)) = variables.get(&definition.name)
        {
            let regex = Regex::new(pattern).map_err(|_| HarmonyError::VariableValidation {
                name: definition.name.clone(),
                pattern: pattern.clone(),
            })?;

            if !regex.is_match(value) {
                return Err(HarmonyError::VariableValidation {
                    name: definition.name.clone(),
                    pattern: pattern.clone(),
                });
            }
        }
    }

    Ok(())
}

fn path_to_template_string(path: &Path) -> String {
    let segments: Vec<_> = path
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect();
    segments.join("/")
}

fn render_template(
    input: &str,
    variables: &BTreeMap<String, Value>,
) -> Result<String, HarmonyError> {
    let pattern = Regex::new(r"\{\{\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*\}\}")
        .map_err(|_| HarmonyError::RenderMissingVariable(String::from("invalid renderer regex")))?;

    let mut rendered = String::with_capacity(input.len());
    let mut last_index = 0usize;

    for captures in pattern.captures_iter(input) {
        let whole = captures.get(0).expect("whole match");
        let name = captures.get(1).expect("variable name").as_str();
        rendered.push_str(&input[last_index..whole.start()]);

        let value = variables
            .get(name)
            .ok_or_else(|| HarmonyError::RenderMissingVariable(name.to_string()))?;
        rendered.push_str(&render_value(value));
        last_index = whole.end();
    }

    rendered.push_str(&input[last_index..]);
    Ok(rendered)
}

fn render_value(value: &Value) -> String {
    match value {
        Value::String(inner) => inner.clone(),
        Value::Bool(inner) => inner.to_string(),
        Value::Number(inner) => inner.to_string(),
        Value::Null => String::from("null"),
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use serde_json::json;

    use super::{WriteAction, apply_plan, plan_generation};

    #[test]
    fn plan_renders_paths_and_contents_deterministically() {
        let template = TestDir::new("plan_template");
        let output = TestDir::new("plan_output");

        fs::create_dir_all(template.path().join("files/src")).expect("template files");
        fs::write(
            template.path().join("template.json"),
            r#"{
                "id": "rust-lib",
                "name": "Rust Library",
                "description": "test",
                "variables": [
                    { "name": "project_name", "type": "string", "required": true, "regex": "^[a-z-]+$" }
                ]
            }"#,
        )
        .expect("manifest");
        fs::write(
            template.path().join("files/src/{{ project_name }}.rs"),
            "pub const NAME: &str = \"{{ project_name }}\";\n",
        )
        .expect("template file");

        let plan = plan_generation(
            template.path(),
            output.path(),
            json!({ "project_name": "demo-lib" }),
            false,
        )
        .expect("plan");

        assert_eq!(plan.files.len(), 1);
        assert_eq!(plan.files[0].relative_output, PathBuf::from("src/demo-lib.rs"));
        assert_eq!(plan.files[0].contents, "pub const NAME: &str = \"demo-lib\";\n");
        assert_eq!(plan.files[0].action, WriteAction::Create);
    }

    #[test]
    fn apply_writes_the_planned_files() {
        let template = TestDir::new("apply_template");
        let output = TestDir::new("apply_output");

        fs::create_dir_all(template.path().join("files")).expect("template files");
        fs::write(
            template.path().join("template.json"),
            r#"{
                "id": "simple",
                "name": "Simple",
                "variables": []
            }"#,
        )
        .expect("manifest");
        fs::write(template.path().join("files/README.md"), "# Hello\n").expect("template file");

        let plan = plan_generation(template.path(), output.path(), json!({}), false).expect("plan");
        apply_plan(&plan).expect("apply");

        let written = fs::read_to_string(output.path().join("README.md")).expect("written file");
        assert_eq!(written, "# Hello\n");
    }

    #[test]
    fn overwrite_requires_force() {
        let template = TestDir::new("overwrite_template");
        let output = TestDir::new("overwrite_output");

        fs::create_dir_all(template.path().join("files")).expect("template files");
        fs::write(
            template.path().join("template.json"),
            r#"{
                "id": "simple",
                "name": "Simple",
                "variables": []
            }"#,
        )
        .expect("manifest");
        fs::write(template.path().join("files/file.txt"), "content").expect("template file");
        fs::write(output.path().join("file.txt"), "existing").expect("existing file");

        let result = plan_generation(template.path(), output.path(), json!({}), false);
        assert!(result.is_err());
    }

    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time")
                .as_nanos();
            let path = std::env::temp_dir().join(format!("harmony_{label}_{nanos}"));
            fs::create_dir_all(&path).expect("create test directory");
            Self { path }
        }

        fn path(&self) -> &PathBuf {
            &self.path
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
