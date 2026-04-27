use anyhow::Result;
use colored::Colorize;
use harmony_core::{GenerationPlan, WriteAction};
use serde_json::Value;

use crate::bootstrap::BootstrapPlan;
use crate::templates::TemplateSummary;

pub fn print_plan(plan: &GenerationPlan, bootstrap: Option<&BootstrapPlan>, bootstrap_enabled: bool) {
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

    if let Some(bootstrap) = bootstrap {
        println!("\n{} {}", "Bootstrap provider:".bright_blue().bold(), bootstrap_label(bootstrap));
        if bootstrap_enabled {
            println!("{}", "Bootstrap execution is enabled for apply.".dimmed());
        }
    }
    print_scripts(plan);
}

pub fn plan_to_json(plan: &GenerationPlan, bootstrap: Option<&BootstrapPlan>, bootstrap_enabled: bool) -> Value {
    serde_json::json!({
        "template": { "id": plan.manifest.id, "name": plan.manifest.name, "description": plan.manifest.description },
        "bootstrap": bootstrap.map(bootstrap_to_json),
        "bootstrap_enabled": bootstrap_enabled && bootstrap.is_some(),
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
        if let Some(kind) = template.bootstrap_kind() {
            println!("  bootstrap: {}", kind);
        }
        println!("  {}", template.path.display().to_string().dimmed());
    }
    println!();
}

pub fn print_json(value: &Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn bootstrap_label(plan: &BootstrapPlan) -> &'static str {
    match plan {
        BootstrapPlan::SpringInitializr(_) => "spring-initializr",
        BootstrapPlan::Command(_) => "command",
    }
}

fn bootstrap_to_json(plan: &BootstrapPlan) -> Value {
    match plan {
        BootstrapPlan::SpringInitializr(spec) => serde_json::json!({
            "kind": "spring-initializr",
            "url": spec.url,
        }),
        BootstrapPlan::Command(spec) => serde_json::json!({
            "kind": "command",
            "program": spec.program,
            "args": spec.args,
            "working_dir": spec.working_dir,
        }),
    }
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
