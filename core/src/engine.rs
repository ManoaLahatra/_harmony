use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use regex::Regex;
use serde_json::Value;
use tera::{Context, Tera};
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
    let files_root = template_root.join("files");
    if !files_root.is_dir() {
        return Err(HarmonyError::MissingFilesDirectory(files_root));
    }

    let manifest = load_manifest(template_root)?;
    let normalized_vars = normalize_variables(variables)?;
    validate_variables_map(&manifest.variables, &normalized_vars)?;

    let mut tera = Tera::default();
    let mut context = Context::new();
    for (key, val) in &normalized_vars {
        context.insert(key, val);
    }

    let mut template_files = Vec::new();
    for entry in WalkDir::new(&files_root) {
        let entry = entry?;
        if entry.file_type().is_file() {
            let path = entry.into_path();
            let relative_template = path
                .strip_prefix(&files_root)
                .expect("walked file must be under files root");
            let template_name = path_to_template_string(relative_template);
            
            let bytes = fs::read(&path)?;
            let contents = String::from_utf8(bytes).map_err(|_| HarmonyError::NonUtf8Template(path.clone()))?;
            
            tera.add_raw_template(&template_name, &contents)?;
            template_files.push((path, template_name));
        }
    }

    template_files.sort_by(|(_, left_name), (_, right_name)| left_name.cmp(right_name));

    let mut planned_files = Vec::with_capacity(template_files.len());
    for (source, template_name) in template_files {
        // Render path
        let rendered_relative = Tera::one_off(&template_name, &context, false)?;
        if rendered_relative.trim().is_empty() {
            continue;
        }
        let relative_output = PathBuf::from(rendered_relative);
        let absolute_output = output_root.join(&relative_output);

        // Render content
        let rendered_contents = tera.render(&template_name, &context)?;
        if rendered_contents.trim().is_empty() {
            continue;
        }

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

pub fn load_manifest(template_root: &Path) -> Result<TemplateManifest, HarmonyError> {
    let manifest_path = template_root.join("template.json");
    if !manifest_path.exists() {
        return Err(HarmonyError::MissingManifest(manifest_path));
    }

    let manifest: TemplateManifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
    Ok(manifest)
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

pub fn validate_variables_map(
    definitions: &[VariableDefinition],
    variables: &BTreeMap<String, Value>,
) -> Result<(), HarmonyError> {
    for definition in definitions {
        if definition.required && !variables.contains_key(&definition.name) {
            return Err(HarmonyError::MissingVariable(definition.name.clone()));
        }

        if let Some(value) = variables.get(&definition.name) {
            validate_variable_type(definition, value)?;
            validate_variable_choice(definition, value)?;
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

fn validate_variable_type(
    definition: &VariableDefinition,
    value: &Value,
) -> Result<(), HarmonyError> {
    let valid = match definition.kind.as_str() {
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "number" => value.is_number(),
        _ => true,
    };

    if valid {
        Ok(())
    } else {
        Err(HarmonyError::VariableType {
            name: definition.name.clone(),
            expected: definition.kind.clone(),
            actual: json_type_name(value).to_string(),
        })
    }
}

fn validate_variable_choice(
    definition: &VariableDefinition,
    value: &Value,
) -> Result<(), HarmonyError> {
    if definition.choices.is_empty() || definition.choices.iter().any(|choice| choice == value) {
        return Ok(());
    }

    let choices = definition
        .choices
        .iter()
        .map(value_to_display)
        .collect::<Vec<_>>()
        .join(", ");

    Err(HarmonyError::VariableChoice {
        name: definition.name.clone(),
        choices,
    })
}

fn path_to_template_string(path: &Path) -> String {
    let segments: Vec<_> = path
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect();
    segments.join("/")
}

fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn value_to_display(value: &Value) -> String {
    match value {
        Value::String(inner) => inner.clone(),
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

    #[test]
    fn empty_rendered_files_are_skipped() {
        let template = TestDir::new("skip_empty_template");
        let output = TestDir::new("skip_empty_output");

        fs::create_dir_all(template.path().join("files")).expect("template files");
        fs::write(
            template.path().join("template.json"),
            r#"{
                "id": "conditional",
                "name": "Conditional",
                "variables": [
                    { "name": "enabled", "type": "boolean", "required": true }
                ]
            }"#,
        )
        .expect("manifest");
        fs::write(
            template.path().join("files/feature.txt"),
            "{% if enabled %}feature on{% endif %}",
        )
        .expect("template file");

        let plan = plan_generation(
            template.path(),
            output.path(),
            json!({ "enabled": false }),
            false,
        )
        .expect("plan");

        assert!(plan.files.is_empty());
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
