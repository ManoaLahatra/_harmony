use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};

#[derive(Debug, Clone)]
pub struct CommandInput {
    pub template_ref: Option<String>,
    pub output: PathBuf,
    pub vars: Option<PathBuf>,
    pub force: bool,
    pub interactive: bool,
    pub bootstrap_base: bool,
    pub set_values: Vec<String>,
}

pub fn build_command() -> Command {
    Command::new("harmony")
        .about("Deterministic project generator")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(command_spec("plan", "Build a dry-run generation plan").arg(json_arg()))
        .subcommand(command_spec("apply", "Apply a generation plan to disk"))
        .subcommand(Command::new("list").about("List available local templates"))
        .subcommand(
            Command::new("vars")
                .about("Generate a vars.json stub for a template")
                .arg(template_arg(true)),
        )
}

pub fn parse_input(matches: &ArgMatches) -> anyhow::Result<CommandInput> {
    Ok(CommandInput {
        template_ref: matches.get_one::<String>("template").cloned(),
        output: matches
            .get_one::<String>("output")
            .map(PathBuf::from)
            .context("missing --output")?,
        vars: matches.get_one::<String>("vars").map(PathBuf::from),
        force: matches.get_flag("force"),
        interactive: matches.get_flag("interactive"),
        bootstrap_base: matches.get_flag("bootstrap-base"),
        set_values: matches
            .get_many::<String>("set")
            .map(|values| values.cloned().collect())
            .unwrap_or_default(),
    })
}

fn command_spec(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .arg(template_arg(false))
        .arg(output_arg())
        .arg(vars_arg())
        .arg(set_arg())
        .arg(interactive_arg())
        .arg(bootstrap_arg())
        .arg(force_arg())
}

fn template_arg(required: bool) -> Arg {
    Arg::new("template")
        .short('t')
        .long("template")
        .required(required)
        .value_name("PATH_OR_ID")
        .help("Template path or local template id")
}

fn output_arg() -> Arg {
    Arg::new("output")
        .short('o')
        .long("output")
        .required(true)
        .value_name("PATH")
        .help("Path to the output directory")
}

fn vars_arg() -> Arg {
    Arg::new("vars").short('v').long("vars").value_name("PATH").help("Path to a JSON variables file")
}

fn set_arg() -> Arg {
    Arg::new("set")
        .long("set")
        .value_name("KEY=VALUE")
        .help("Set or override one variable directly on the command line")
        .action(ArgAction::Append)
}

fn interactive_arg() -> Arg {
    Arg::new("interactive").short('i').long("interactive").action(ArgAction::SetTrue).help("Prompt for variables interactively")
}

fn bootstrap_arg() -> Arg {
    Arg::new("bootstrap-base")
        .long("bootstrap-base")
        .alias("fetch-upstream")
        .action(ArgAction::SetTrue)
        .help("Run the template bootstrap provider before applying the Harmony overlay")
}

fn force_arg() -> Arg {
    Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force overwrite existing files")
}

fn json_arg() -> Arg {
    Arg::new("json").long("json").help("Output plan in JSON format").action(ArgAction::SetTrue)
}

use anyhow::Context;
