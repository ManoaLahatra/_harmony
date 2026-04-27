use std::{fs, path::{Path, PathBuf}, process::{Command, Stdio}};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::context::{BootstrapPlan, CommandPlan, render_template};

#[derive(Debug, Clone, Deserialize)]
pub struct CommandBootstrap {
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub working_dir: Option<String>,
    #[serde(default)]
    pub environment: Vec<CommandEnvironmentEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommandEnvironmentEntry {
    pub name: String,
    pub value: String,
}

pub fn plan(config: &CommandBootstrap, values: &Map<String, Value>, output: &Path) -> Result<BootstrapPlan> {
    let working_dir = config
        .working_dir
        .as_deref()
        .map(|path| render_template(path, values, output))
        .transpose()?
        .map(Into::into)
        .unwrap_or_else(|| output.parent().unwrap_or_else(|| Path::new(".")).to_path_buf());
    let program = render_template(&config.program, values, output)?;
    let args = config
        .args
        .iter()
        .map(|arg| render_template(arg, values, output))
        .collect::<Result<Vec<_>>>()?;
    let environment = config
        .environment
        .iter()
        .map(|entry| {
            Ok((
                render_template(&entry.name, values, output)?,
                render_template(&entry.value, values, output)?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(BootstrapPlan::Command(CommandPlan {
        program,
        args,
        working_dir,
        environment,
        output_dir: output.to_path_buf(),
    }))
}

pub fn execute(plan: &CommandPlan, force: bool) -> Result<()> {
    ensure_output_ready(&plan.output_dir, force)?;
    fs::create_dir_all(&plan.working_dir)?;
    let program = PathBuf::from(&plan.program);
    let status = build_command(&program, &plan.args)
        .current_dir(&plan.working_dir)
        .envs(plan.environment.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| format!("failed to run bootstrap command `{}`", plan.program))?;

    if status.success() {
        Ok(())
    } else {
        bail!("bootstrap command exited with status {status}")
    }
}

fn ensure_output_ready(output: &Path, force: bool) -> Result<()> {
    if output.exists() && output.read_dir()?.next().is_some() && !force {
        bail!("output directory is not empty; use --force to allow bootstrap execution");
    }
    Ok(())
}

fn build_command(program: &Path, args: &[String]) -> Command {
    #[cfg(windows)]
    {
        let extension = program.extension().and_then(|ext| ext.to_str());
        if extension.is_none() || matches!(extension, Some("cmd" | "bat")) {
            let mut command = Command::new("cmd.exe");
            command.arg("/c").arg(program);
            command.args(args);
            return command;
        }
    }

    let mut command = Command::new(program);
    command.args(args);
    command
}
