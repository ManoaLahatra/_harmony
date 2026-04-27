use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use clap::{Arg, ArgAction, Command};
use harmony_core::{WriteAction, apply_plan, plan_generation};
use serde_json::Value;

fn main() -> Result<()> {
    let matches = build_command().get_matches();

    match matches.subcommand() {
        Some(("plan", submatches)) => {
            let input = parse_input(submatches)?;
            let variables = load_variables(&input.vars)?;
            let plan = plan_generation(&input.template, &input.output, variables, input.force)?;
            print_plan(&plan);
        }
        Some(("apply", submatches)) => {
            let input = parse_input(submatches)?;
            let variables = load_variables(&input.vars)?;
            let plan = plan_generation(&input.template, &input.output, variables, input.force)?;
            print_plan(&plan);
            apply_plan(&plan)?;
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
        .subcommand(command_spec("plan", "Build a dry-run generation plan"))
        .subcommand(command_spec("apply", "Apply a generation plan to disk"))
}

fn command_spec(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .arg(
            Arg::new("template")
                .long("template")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            Arg::new("output")
                .long("output")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            Arg::new("vars")
                .long("vars")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            Arg::new("force")
                .long("force")
                .action(ArgAction::SetTrue),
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

fn print_plan(plan: &harmony_core::GenerationPlan) {
    println!("Template: {} ({})", plan.manifest.name, plan.manifest.id);
    for file in &plan.files {
        let action = match file.action {
            WriteAction::Create => "create",
            WriteAction::Overwrite => "overwrite",
        };
        println!("[{}] {}", action, file.relative_output.display());
    }
}
