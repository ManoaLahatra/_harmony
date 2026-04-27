use std::{fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};
use clap::{Arg, ArgAction, Command};
use colored::Colorize;
use harmony_core::{
    WriteAction, apply_plan, plan_generation, GenerationPlan,
    model::TemplateManifest,
};
use serde_json::Value;

fn main() -> Result<()> {
    let matches = build_command().get_matches();

    match matches.subcommand() {
        Some(("plan", submatches)) => {
            let input = parse_input(submatches)?;
            let variables = load_variables(&input.vars)?;
            let plan = plan_generation(&input.template, &input.output, variables, input.force)?;
            
            if submatches.get_flag("json") {
                println!("{}", serde_json::to_string_pretty(&plan.files.iter().map(|f| {
                    serde_json::json!({
                        "relative_output": f.relative_output,
                        "action": format!("{:?}", f.action).to_lowercase()
                    })
                }).collect::<Vec<_>>())?);
            } else {
                print_plan(&plan);
            }
        }
        Some(("apply", submatches)) => {
            let input = parse_input(submatches)?;
            let variables = load_variables(&input.vars)?;
            let plan = plan_generation(&input.template, &input.output, variables, input.force)?;
            print_plan(&plan);
            
            println!("\n{}", "Applying plan...".yellow().bold());
            apply_plan(&plan)?;
            println!("{}", "Success: Project generated!".green().bold());
        }
        Some(("list", _)) => {
            list_templates()?;
        }
        Some(("vars", submatches)) => {
            let template_path = submatches.get_one::<String>("template").map(PathBuf::from).unwrap();
            generate_vars_stub(&template_path)?;
        }
        _ => {}
    }

    Ok(())
}

struct CommandInput {
    template: PathBuf,
    output: PathBuf,
    vars: PathBuf,
    force: bool,
}

fn build_command() -> Command {
    Command::new("harmony")
        .about("Deterministic project generator")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            command_spec("plan", "Build a dry-run generation plan")
                .arg(
                    Arg::new("json")
                        .long("json")
                        .help("Output plan in JSON format")
                        .action(ArgAction::SetTrue),
                )
        )
        .subcommand(command_spec("apply", "Apply a generation plan to disk"))
        .subcommand(Command::new("list").about("List available local templates"))
        .subcommand(
            Command::new("vars")
                .about("Generate a vars.json stub for a template")
                .arg(
                    Arg::new("template")
                        .short('t')
                        .long("template")
                        .required(true)
                        .value_name("PATH")
                        .help("Path to the template directory"),
                )
        )
}

fn command_spec(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .arg(
            Arg::new("template")
                .short('t')
                .long("template")
                .required(true)
                .value_name("PATH")
                .help("Path to the template directory"),
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .required(true)
                .value_name("PATH")
                .help("Path to the output directory"),
        )
        .arg(
            Arg::new("vars")
                .short('v')
                .long("vars")
                .required(true)
                .value_name("PATH")
                .help("Path to the JSON variables file"),
        )
        .arg(
            Arg::new("force")
                .short('f')
                .long("force")
                .action(ArgAction::SetTrue)
                .help("Force overwrite existing files"),
        )
}

fn parse_input(matches: &clap::ArgMatches) -> Result<CommandInput> {
    let template = matches
        .get_one::<String>("template")
        .map(PathBuf::from)
        .context("missing --template")?;
    let output = matches
        .get_one::<String>("output")
        .map(PathBuf::from)
        .context("missing --output")?;
    let vars = matches
        .get_one::<String>("vars")
        .map(PathBuf::from)
        .context("missing --vars")?;
    let force = matches.get_flag("force");

    Ok(CommandInput {
        template,
        output,
        vars,
        force,
    })
}

fn load_variables(path: &PathBuf) -> Result<Value> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read variables file at {}", path.display()))?;
    let value = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse variables file at {}", path.display()))?;
    Ok(value)
}

fn print_plan(plan: &GenerationPlan) {
    println!("\n{} {} ({})", "Template:".bright_blue().bold(), plan.manifest.name.bold(), plan.manifest.id.dimmed());
    if !plan.manifest.description.is_empty() {
        println!("{}\n", plan.manifest.description.italic());
    }

    for file in &plan.files {
        let (action_str, color_action) = match file.action {
            WriteAction::Create => ("CREATE", file.relative_output.display().to_string().green()),
            WriteAction::Overwrite => ("OVERWRITE", file.relative_output.display().to_string().yellow()),
        };
        println!("  {:10} {}", action_str.bold(), color_action);
    }

    if !plan.manifest.scripts.is_empty() {
        println!("\n{}", "Post-generation scripts:".bright_blue().bold());
        for script in &plan.manifest.scripts {
            println!("  - {}: {}", script.name.bold(), script.command.dimmed());
            if !script.description.is_empty() {
                println!("    {}", script.description.italic());
            }
        }
        println!("\n{}", "Note: Automated script execution is not yet supported in this version.".dimmed());
    }
}

fn list_templates() -> Result<()> {
    let templates_dir = Path::new("templates");
    if !templates_dir.exists() {
        println!("{}", "No templates directory found.".yellow());
        return Ok(());
    }

    println!("\n{}", "Available Templates:".bright_blue().bold());
    
    for entry in fs::read_dir(templates_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let manifest_path = path.join("template.json");
            if manifest_path.exists() {
                let content = fs::read_to_string(&manifest_path)?;
                let manifest: serde_json::Value = serde_json::from_str(&content)?;
                
                let name = manifest["name"].as_str().unwrap_or("Unnamed");
                let id = manifest["id"].as_str().unwrap_or("unknown");
                let desc = manifest["description"].as_str().unwrap_or("");
                
                println!("- {} ({})", name.bold(), id.dimmed());
                if !desc.is_empty() {
                    println!("  {}", desc.italic());
                }
            }
        }
    }
    println!();
    Ok(())
}

fn generate_vars_stub(template_path: &Path) -> Result<()> {
    let manifest_path = template_path.join("template.json");
    let content = fs::read_to_string(&manifest_path)
        .with_context(|| format!("failed to read manifest at {}", manifest_path.display()))?;
    let manifest: TemplateManifest = serde_json::from_str(&content)?;

    let mut stub = serde_json::Map::new();
    for var in manifest.variables {
        let default_val = match var.kind.as_str() {
            "string" => Value::String(format!("<{}>", var.name)),
            "boolean" => Value::Bool(false),
            "number" => Value::Number(0.into()),
            _ => Value::Null,
        };
        stub.insert(var.name, default_val);
    }

    let json = serde_json::to_string_pretty(&Value::Object(stub))?;
    println!("{}", json);
    Ok(())
}
