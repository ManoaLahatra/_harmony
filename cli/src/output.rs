use anyhow::Result;
use colored::Colorize;
use harmony_core::{GenerationPlan, WriteAction};
use serde_json::Value;

use crate::templates::TemplateSummary;

pub fn print_plan(plan: &GenerationPlan, fetch_upstream: bool) {
    println!("\n{} {} ({})", "Template:".bright_blue().bold(), plan.manifest.name.bold(), plan.manifest.id.dimmed());
    if !plan.manifest.description.is_empty() {
        println!("{}\n", plan.manifest.description.italic());
    }

    for file in &plan.files {
        let (action, path) = match file.action {
            WriteAction::Create => ("CREATE", file.relative_output.display().to_string().green()),
            WriteAction::Overwrite => ("OVERWRITE", file.relative_output.display().to_string().yellow()),
        };
        println!("  {:10} {}", action.bold(), path);
    }

    if fetch_upstream && plan.manifest.upstream.is_some() {
        println!("\n{}", "Upstream starter fetch is enabled for apply.".bright_blue().bold());
    }
    print_scripts(plan);
}

pub fn plan_to_json(plan: &GenerationPlan, fetch_upstream: bool) -> Value {
    serde_json::json!({
        "template": { "id": plan.manifest.id, "name": plan.manifest.name, "description": plan.manifest.description },
        "fetch_upstream": fetch_upstream && plan.manifest.upstream.is_some(),
        "files": plan.files.iter().map(|file| {
            serde_json::json!({
                "relative_output": file.relative_output,
                "action": match file.action { WriteAction::Create => "create", WriteAction::Overwrite => "overwrite" }
            })
        }).collect::<Vec<_>>()
    })
}

pub fn print_templates(templates: &[TemplateSummary]) {
    println!("\n{}", "Available Templates:".bright_blue().bold());
    for template in templates {
        println!("- {} ({})", template.manifest.name.bold(), template.manifest.id.dimmed());
        if !template.manifest.description.is_empty() {
            println!("  {}", template.manifest.description.italic());
        }
        println!("  {}", template.path.display().to_string().dimmed());
    }
    println!();
}

pub fn print_json(value: &Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn print_scripts(plan: &GenerationPlan) {
    if plan.manifest.scripts.is_empty() {
        return;
    }

    println!("\n{}", "Post-generation scripts:".bright_blue().bold());
    for script in &plan.manifest.scripts {
        println!("  - {}: {}", script.name.bold(), script.command.dimmed());
        if !script.description.is_empty() {
            println!("    {}", script.description.italic());
        }
    }
    println!("\n{}", "Note: Automated script execution is not yet supported in this version.".dimmed());
}
