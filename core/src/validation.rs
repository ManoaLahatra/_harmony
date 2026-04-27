use std::collections::BTreeMap;

use regex::Regex;
use serde_json::Value;

use crate::{
    HarmonyError,
    model::{VariableCondition, VariableDefinition},
};

pub fn validate_variables_map(
    definitions: &[VariableDefinition],
    variables: &BTreeMap<String, Value>,
) -> Result<(), HarmonyError> {
    for definition in definitions {
        if !is_variable_enabled(definition.when.as_ref(), variables) {
            continue;
        }

        if definition.required && !variables.contains_key(&definition.name) {
            return Err(HarmonyError::MissingVariable(definition.name.clone()));
        }

        if let Some(value) = variables.get(&definition.name) {
            validate_variable_type(definition, value)?;
            validate_variable_choice(definition, value)?;
            validate_variable_regex(definition, value)?;
        }
    }

    Ok(())
}

pub fn is_variable_enabled(
    condition: Option<&VariableCondition>,
    variables: &BTreeMap<String, Value>,
) -> bool {
    match condition {
        Some(rule) => variables.get(&rule.variable).is_some_and(|value| value == &rule.equals),
        None => true,
    }
}

fn validate_variable_type(definition: &VariableDefinition, value: &Value) -> Result<(), HarmonyError> {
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

fn validate_variable_choice(definition: &VariableDefinition, value: &Value) -> Result<(), HarmonyError> {
    if definition.choices.is_empty() || definition.choices.iter().any(|choice| choice == value) {
        return Ok(());
    }

    let choices = definition.choices.iter().map(value_to_display).collect::<Vec<_>>().join(", ");
    Err(HarmonyError::VariableChoice { name: definition.name.clone(), choices })
}

fn validate_variable_regex(definition: &VariableDefinition, value: &Value) -> Result<(), HarmonyError> {
    if let Some(pattern) = &definition.regex && let Value::String(inner) = value {
        let regex = Regex::new(pattern).map_err(|_| HarmonyError::VariableValidation {
            name: definition.name.clone(),
            pattern: pattern.clone(),
        })?;
        if !regex.is_match(inner) {
            return Err(HarmonyError::VariableValidation {
                name: definition.name.clone(),
                pattern: pattern.clone(),
            });
        }
    }
    Ok(())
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
