use std::{path::Path, process::{Command, Stdio}};

use anyhow::{Context, Result, bail};
use colored::Colorize;
use harmony_core::GenerationPlan;

use crate::prompt::confirm;

pub fn run_scripts(plan: &GenerationPlan, output_root: &Path) -> Result<()> {
    if plan.manifest.scripts.is_empty() {
        return Ok(());
    }

    println!("\n{}", "Post-generation scripts:".bright_blue().bold());
    for script in &plan.manifest.scripts {
        println!("  - {}: {}", script.name.bold(), script.command.dimmed());
        if !script.description.is_empty() {
            println!("    {}", script.description.italic());
        }
    }

    if confirm("Do you want to run these scripts?")? {
        for script in &plan.manifest.scripts {
            execute_script(script.name.as_str(), &script.command, output_root)?;
        }
    }

    Ok(())
}

fn execute_script(name: &str, command_str: &str, working_dir: &Path) -> Result<()> {
    println!("\n{} {}...", "Executing".yellow().bold(), name.bold());
    
    let parts = shlex::split(command_str)
        .with_context(|| format!("failed to parse command for script `{}`", name))?;
    
    if parts.is_empty() {
        bail!("script `{}` has an empty command", name);
    }

    let program = &parts[0];
    let args = &parts[1..];

    let mut command = build_command(program, args);
    let status = command
        .current_dir(working_dir)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| format!("failed to start script `{}`", name))?;

    if status.success() {
        println!("{} {} {}", "Script".green(), name.bold(), "completed successfully".green());
        Ok(())
    } else {
        bail!("script `{}` failed with status {}", name, status)
    }
}

fn build_command(program: &str, args: &[String]) -> Command {
    #[cfg(windows)]
    {
        // On Windows, if we're trying to run something that looks like a shell command
        // or a script without a clear extension, wrap it in cmd.exe
        let mut command = Command::new("cmd.exe");
        command.arg("/c").arg(program);
        command.args(args);
        command
    }

    #[cfg(not(windows))]
    {
        let mut command = Command::new(program);
        command.args(args);
        command
    }
}
