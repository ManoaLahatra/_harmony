use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result, bail};
use harmony_core::{TemplateManifest, validate_variables_map, model::VariableDefinition};
use serde_json::{Map, Number, Value};

pub fn resolve_variables(
    manifest: &TemplateManifest,
    vars_path: Option<&Path>,
    set_values: &[String],
    interactive: bool,
) -> Result<Map<String, Value>> {
    let mut resolved = Map::new();

    if let Some(path) = vars_path {
        let object = load_variables(path)?.as_object().cloned().context("variables payload must be a JSON object")?;
        resolved.extend(object);
    }

    for definition in &manifest.variables {
        if let Some(default) = &definition.default {
            resolved.entry(definition.name.clone()).or_insert_with(|| default.clone());
        }
    }

    for raw in set_values {
        let (key, value) = parse_set_pair(raw)?;
        let definition = manifest.variables.iter().find(|item| item.name == key).with_context(|| format!("unknown variable `{key}` in --set"))?;
        resolved.insert(key.to_string(), parse_cli_value(value, definition)?);
    }

    if interactive {
        crate::prompt::prompt_for_variables(manifest, &mut resolved)?;
    }

    let ordered: BTreeMap<String, Value> = resolved.clone().into_iter().collect();
    validate_variables_map(&manifest.variables, &ordered)?;
    Ok(resolved)
}

pub fn resolve_prompt_value(
    raw: &str,
    definition: &VariableDefinition,
    default: Option<&Value>,
) -> Result<Option<Value>> {
    if raw.is_empty() {
        return Ok(default.cloned());
    }
    parse_cli_value(raw, definition).map(Some)
}

pub fn validate_single(definition: &VariableDefinition, values: &BTreeMap<String, Value>) -> Result<()> {
    validate_variables_map(std::slice::from_ref(definition), values).map_err(Into::into)
}

pub fn parse_cli_value(raw_value: &str, definition: &VariableDefinition) -> Result<Value> {
    match definition.kind.as_str() {
        "string" => Ok(Value::String(raw_value.to_string())),
        "boolean" => parse_bool_value(raw_value).map(Value::Bool),
        "number" => parse_number_value(raw_value).map(Value::Number),
        _ => Ok(Value::String(raw_value.to_string())),
    }
}

pub fn stub_from_manifest(manifest: &TemplateManifest) -> Value {
    let mut stub = Map::new();
    for var in &manifest.variables {
        let value = var.default.clone().unwrap_or_else(|| match var.kind.as_str() {
            "string" => Value::String(format!("<{}>", var.name)),
            "boolean" => Value::Bool(false),
            "number" => Value::Number(0.into()),
            _ => Value::Null,
        });
        stub.insert(var.name.clone(), value);
    }
    Value::Object(stub)
}

fn load_variables(path: &Path) -> Result<Value> {
    let raw = fs::read_to_string(path).with_context(|| format!("failed to read variables file at {}", path.display()))?;
    serde_json::from_str(&raw).with_context(|| format!("failed to parse variables file at {}", path.display()))
}

fn parse_set_pair(input: &str) -> Result<(&str, &str)> {
    let Some((key, value)) = input.split_once('=') else {
        bail!("invalid --set `{input}`, expected KEY=VALUE");
    };
    if key.trim().is_empty() {
        bail!("invalid --set `{input}`, key cannot be empty");
    }
    Ok((key.trim(), value.trim()))
}

fn parse_bool_value(input: &str) -> Result<bool> {
    match input.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "y" | "on" => Ok(true),
        "false" | "0" | "no" | "n" | "off" => Ok(false),
        _ => bail!("expected a boolean value"),
    }
}

fn parse_number_value(input: &str) -> Result<Number> {
    if let Ok(integer) = input.parse::<i64>() {
        return Ok(Number::from(integer));
    }
    let float = input.parse::<f64>().context("expected a number")?;
    Number::from_f64(float).context("number must be finite")
}
