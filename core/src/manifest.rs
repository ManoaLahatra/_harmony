use std::{collections::BTreeMap, fs, path::Path};

use serde_json::Value;

use crate::{HarmonyError, model::TemplateManifest};

pub fn load_manifest(template_root: &Path) -> Result<TemplateManifest, HarmonyError> {
    let manifest_path = template_root.join("template.json");
    if !manifest_path.exists() {
        return Err(HarmonyError::MissingManifest(manifest_path));
    }

    let manifest: TemplateManifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
    Ok(manifest)
}

pub fn normalize_variables(value: Value) -> Result<BTreeMap<String, Value>, HarmonyError> {
    let object = match value {
        Value::Object(map) => map,
        _ => return Err(HarmonyError::VariablesMustBeObject),
    };

    Ok(object.into_iter().collect())
}
