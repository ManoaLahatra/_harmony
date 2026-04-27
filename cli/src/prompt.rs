use std::{collections::BTreeMap, io::{self, Write}};

use anyhow::{Result, bail};
use harmony_core::{TemplateManifest, is_variable_enabled, model::VariableDefinition};
use serde_json::Value;

use crate::templates::TemplateSummary;

pub fn prompt_for_variables(
    manifest: &TemplateManifest,
    resolved: &mut serde_json::Map<String, Value>,
) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut lookup: BTreeMap<String, Value> = resolved.clone().into_iter().collect();

    println!("\nInteractive variable input");
    for definition in &manifest.variables {
        if !is_variable_enabled(definition.when.as_ref(), &lookup) {
            resolved.remove(&definition.name);
            continue;
        }

        loop {
            write_prompt(&mut stdout, definition, resolved.get(&definition.name).or(definition.default.as_ref()))?;
            let mut buffer = String::new();
            stdin.read_line(&mut buffer)?;
            let raw = buffer.trim();

            match crate::values::resolve_prompt_value(raw, definition, resolved.get(&definition.name).or(definition.default.as_ref())) {
                Ok(Some(value)) => {
                    let mut candidate = lookup.clone();
                    candidate.insert(definition.name.clone(), value.clone());
                    match crate::values::validate_single(definition, &candidate) {
                        Ok(()) => {
                            resolved.insert(definition.name.clone(), value.clone());
                            lookup.insert(definition.name.clone(), value);
                            break;
                        }
                        Err(error) => println!("{error}"),
                    }
                }
                Ok(None) => break,
                Err(error) => println!("{error}"),
            }
        }
    }

    Ok(())
}

pub fn select_template(templates: &[TemplateSummary]) -> Result<TemplateSummary> {
    if templates.is_empty() {
        bail!("no templates are available in the local templates directory")
    }

    println!("\nAvailable templates:");
    for (index, template) in templates.iter().enumerate() {
        println!("{}: {} ({})", index + 1, template.manifest.name, template.manifest.id);
    }

    let mut stdout = io::stdout();
    write!(stdout, "Choose a template number: ")?;
    stdout.flush()?;

    let mut raw = String::new();
    io::stdin().read_line(&mut raw)?;
    let index = raw.trim().parse::<usize>()?;
    templates.get(index.saturating_sub(1)).cloned().ok_or_else(|| anyhow::anyhow!("invalid template selection"))
}

pub fn confirm(message: &str) -> Result<bool> {
    let mut stdout = io::stdout();
    write!(stdout, "\n{message} [y/N]: ")?;
    stdout.flush()?;

    let mut raw = String::new();
    io::stdin().read_line(&mut raw)?;
    let input = raw.trim().to_lowercase();
    Ok(input == "y" || input == "yes")
}

fn write_prompt(
    stdout: &mut io::Stdout,
    definition: &VariableDefinition,
    default: Option<&Value>,
) -> Result<()> {
    let label = definition.prompt.as_deref().unwrap_or(&definition.name);
    let choices = if definition.choices.is_empty() {
        String::new()
    } else {
        format!(
            " [{}]",
            definition.choices.iter().map(value_to_display).collect::<Vec<_>>().join(", ")
        )
    };
    let suffix = default.map(|value| format!(" (default: {})", value_to_display(value))).unwrap_or_default();
    write!(stdout, "{label}{choices}{suffix}: ")?;
    stdout.flush()?;
    Ok(())
}

fn value_to_display(value: &Value) -> String {
    match value {
        Value::String(inner) => inner.clone(),
        _ => value.to_string(),
    }
}
