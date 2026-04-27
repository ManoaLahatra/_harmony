use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use clap::{Arg, ArgAction, Command};
use colored::Colorize;
use harmony_core::{
    GenerationPlan, WriteAction, apply_plan, load_manifest, plan_generation, validate_variables_map,
};
use harmony_core::model::{TemplateManifest, VariableDefinition};
use serde_json::{Map, Number, Value};

fn main() -> Result<()> {
    let matches = build_command().get_matches();

    match matches.subcommand() {
        Some(("plan", submatches)) => {
            let input = parse_input(submatches)?;
            let plan = build_plan(&input)?;

            if submatches.get_flag("json") {
                println!("{}", serde_json::to_string_pretty(&plan_to_json(&plan))?);
            } else {
                print_plan(&plan);
            }
        }
        Some(("apply", submatches)) => {
            let input = parse_input(submatches)?;
            let plan = build_plan(&input)?;
            print_plan(&plan);

            println!("\n{}", "Applying plan...".yellow().bold());
            apply_plan(&plan)?;
            println!("{}", "Success: Project generated!".green().bold());
        }
        Some(("list", _)) => {
            list_templates()?;
        }
        Some(("vars", submatches)) => {
            let template_ref = submatches
                .get_one::<String>("template")
                .context("missing --template")?;
            let template_path = resolve_template_path(template_ref)?;
            generate_vars_stub(&template_path)?;
        }
        _ => {}
    }

    Ok(())
}

struct CommandInput {
    template_ref: String,
    output: PathBuf,
    vars: Option<PathBuf>,
    force: bool,
    interactive: bool,
    set_values: Vec<String>,
}

fn build_command() -> Command {
    Command::new("harmony")
        .about("Deterministic project generator")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            command_spec("plan", "Build a dry-run generation plan").arg(
                Arg::new("json")
                    .long("json")
                    .help("Output plan in JSON format")
                    .action(ArgAction::SetTrue),
            ),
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
                        .value_name("PATH_OR_ID")
                        .help("Template path or local template id"),
                ),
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
                .value_name("PATH_OR_ID")
                .help("Template path or local template id"),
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
                .value_name("PATH")
                .help("Path to a JSON variables file"),
        )
        .arg(
            Arg::new("set")
                .long("set")
                .value_name("KEY=VALUE")
                .help("Set or override one variable directly on the command line")
                .action(ArgAction::Append),
        )
        .arg(
            Arg::new("interactive")
                .short('i')
                .long("interactive")
                .help("Prompt for variables interactively")
                .action(ArgAction::SetTrue),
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
    let template_ref = matches
        .get_one::<String>("template")
        .cloned()
        .context("missing --template")?;
    let output = matches
        .get_one::<String>("output")
        .map(PathBuf::from)
        .context("missing --output")?;
    let vars = matches.get_one::<String>("vars").map(PathBuf::from);
    let force = matches.get_flag("force");
    let interactive = matches.get_flag("interactive");
    let set_values = matches
        .get_many::<String>("set")
        .map(|values| values.cloned().collect())
        .unwrap_or_default();

    Ok(CommandInput {
        template_ref,
        output,
        vars,
        force,
        interactive,
        set_values,
    })
}

fn build_plan(input: &CommandInput) -> Result<GenerationPlan> {
    let template_path = resolve_template_path(&input.template_ref)?;
    let manifest = load_manifest(&template_path)?;
    let variables = resolve_variables(
        &manifest,
        input.vars.as_ref(),
        &input.set_values,
        input.interactive,
    )?;

    let plan = plan_generation(
        &template_path,
        &input.output,
        Value::Object(variables),
        input.force,
    )?;
    Ok(plan)
}

fn resolve_template_path(template_ref: &str) -> Result<PathBuf> {
    let as_path = PathBuf::from(template_ref);
    if as_path.exists() {
        return Ok(as_path);
    }

    let direct_local = Path::new("templates").join(template_ref);
    if direct_local.exists() {
        return Ok(direct_local);
    }

    let templates_dir = Path::new("templates");
    if templates_dir.exists() {
        for entry in fs::read_dir(templates_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let manifest_path = path.join("template.json");
            if !manifest_path.exists() {
                continue;
            }

            let manifest: TemplateManifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
            if manifest.id == template_ref || manifest.name == template_ref {
                return Ok(path);
            }
        }
    }

    bail!("template `{template_ref}` was not found as a path or local template id")
}

fn resolve_variables(
    manifest: &TemplateManifest,
    vars_path: Option<&PathBuf>,
    set_values: &[String],
    interactive: bool,
) -> Result<Map<String, Value>> {
    let mut resolved = Map::new();

    if let Some(path) = vars_path {
        let loaded = load_variables(path)?;
        let object = loaded
            .as_object()
            .cloned()
            .context("variables payload must be a JSON object")?;
        resolved.extend(object);
    }

    for definition in &manifest.variables {
        if let Some(default_value) = &definition.default {
            resolved.entry(definition.name.clone()).or_insert_with(|| default_value.clone());
        }
    }

    for raw in set_values {
        let (key, raw_value) = parse_set_pair(raw)?;
        let definition = manifest
            .variables
            .iter()
            .find(|item| item.name == key)
            .with_context(|| format!("unknown variable `{key}` in --set"))?;
        let parsed = parse_cli_value(raw_value, definition)
            .with_context(|| format!("invalid value for variable `{key}`"))?;
        resolved.insert(key.to_string(), parsed);
    }

    if interactive {
        prompt_for_variables(manifest, &mut resolved)?;
    }

    let ordered: BTreeMap<String, Value> = resolved.clone().into_iter().collect();
    validate_variables_map(&manifest.variables, &ordered)?;
    Ok(resolved)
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

fn parse_cli_value(raw_value: &str, definition: &VariableDefinition) -> Result<Value> {
    match definition.kind.as_str() {
        "string" => Ok(Value::String(raw_value.to_string())),
        "boolean" => parse_bool_value(raw_value).map(Value::Bool),
        "number" => parse_number_value(raw_value).map(Value::Number),
        _ => Ok(Value::String(raw_value.to_string())),
    }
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

fn prompt_for_variables(manifest: &TemplateManifest, resolved: &mut Map<String, Value>) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    println!("\n{}", "Interactive variable input".bright_blue().bold());
    for definition in &manifest.variables {
        loop {
            let label = definition
                .prompt
                .as_deref()
                .or({
                    if definition.description.is_empty() {
                        None
                    } else {
                        Some(definition.description.as_str())
                    }
                })
                .unwrap_or(&definition.name);

            let current = resolved.get(&definition.name);
            let default_hint = current
                .map(value_to_display)
                .or_else(|| definition.default.as_ref().map(value_to_display))
                .unwrap_or_default();

            let choices_hint = if definition.choices.is_empty() {
                String::new()
            } else {
                format!(
                    " [{}]",
                    definition
                        .choices
                        .iter()
                        .map(value_to_display)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };

            let suffix = if default_hint.is_empty() {
                String::new()
            } else {
                format!(" (default: {default_hint})")
            };

            write!(stdout, "{}{}{}: ", label.bold(), choices_hint.dimmed(), suffix.dimmed())?;
            stdout.flush()?;

            let mut buffer = String::new();
            stdin.read_line(&mut buffer)?;
            let raw = buffer.trim();

            if raw.is_empty() {
                if let Some(existing) = resolved.get(&definition.name).cloned() {
                    resolved.insert(definition.name.clone(), existing);
                    break;
                }
                if let Some(default_value) = &definition.default {
                    resolved.insert(definition.name.clone(), default_value.clone());
                    break;
                }
                if definition.required {
                    println!("{}", "This value is required.".red());
                    continue;
                }
                break;
            }

            match parse_cli_value(raw, definition) {
                Ok(value) => {
                    let mut candidate = resolved.clone();
                    candidate.insert(definition.name.clone(), value.clone());
                    let ordered: BTreeMap<String, Value> = candidate.into_iter().collect();
                    match validate_variables_map(std::slice::from_ref(definition), &ordered) {
                        Ok(()) => {
                            resolved.insert(definition.name.clone(), value);
                            break;
                        }
                        Err(error) => {
                            println!("{}", error.to_string().red());
                        }
                    }
                }
                Err(error) => {
                    println!("{}", error.to_string().red());
                }
            }
        }
    }

    Ok(())
}

fn load_variables(path: &PathBuf) -> Result<Value> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read variables file at {}", path.display()))?;
    let value = serde_json::from_str(&raw)
        .with_context(|| format!("failed to parse variables file at {}", path.display()))?;
    Ok(value)
}

fn print_plan(plan: &GenerationPlan) {
    println!(
        "\n{} {} ({})",
        "Template:".bright_blue().bold(),
        plan.manifest.name.bold(),
        plan.manifest.id.dimmed()
    );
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
        println!(
            "\n{}",
            "Note: Automated script execution is not yet supported in this version.".dimmed()
        );
    }
}

fn plan_to_json(plan: &GenerationPlan) -> Value {
    serde_json::json!({
        "template": {
            "id": plan.manifest.id,
            "name": plan.manifest.name,
            "description": plan.manifest.description,
        },
        "files": plan.files.iter().map(|file| {
            serde_json::json!({
                "relative_output": file.relative_output,
                "action": match file.action {
                    WriteAction::Create => "create",
                    WriteAction::Overwrite => "overwrite",
                }
            })
        }).collect::<Vec<_>>()
    })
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
        if !path.is_dir() {
            continue;
        }

        let manifest_path = path.join("template.json");
        if !manifest_path.exists() {
            continue;
        }

        let manifest: TemplateManifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
        println!("- {} ({})", manifest.name.bold(), manifest.id.dimmed());
        if !manifest.description.is_empty() {
            println!("  {}", manifest.description.italic());
        }
        println!("  {}", path.display().to_string().dimmed());
    }
    println!();
    Ok(())
}

fn generate_vars_stub(template_path: &Path) -> Result<()> {
    let manifest = load_manifest(template_path)?;
    let mut stub = serde_json::Map::new();
    for var in manifest.variables {
        let value = var
            .default
            .unwrap_or_else(|| match var.kind.as_str() {
                "string" => Value::String(format!("<{}>", var.name)),
                "boolean" => Value::Bool(false),
                "number" => Value::Number(0.into()),
                _ => Value::Null,
            });
        stub.insert(var.name, value);
    }

    let json = serde_json::to_string_pretty(&Value::Object(stub))?;
    println!("{}", json);
    Ok(())
}

fn value_to_display(value: &Value) -> String {
    match value {
        Value::String(inner) => inner.clone(),
        _ => value.to_string(),
    }
}
