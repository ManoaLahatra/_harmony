use anyhow::{Context, Result};
use colored::Colorize;
use serde_json::Value;

use crate::{
    args::{build_command, parse_input},
    bootstrap::{execute_bootstrap, plan_bootstrap},
    overlay::{apply_overlays, filter_plan, resolve_overlays},
    output::{plan_to_json, print_json, print_plan, print_templates},
    templates::{list_local_templates, resolve_template, resolve_template_path},
    values::{resolve_variables, stub_from_manifest},
};

pub fn run() -> Result<()> {
    let matches = build_command().get_matches();
    match matches.subcommand() {
        Some(("plan", submatches)) => handle_plan(submatches.get_flag("json"), parse_input(submatches)?),
        Some(("apply", submatches)) => handle_apply(parse_input(submatches)?),
        Some(("list", _)) => handle_list(),
        Some(("vars", submatches)) => handle_vars(submatches.get_one::<String>("template").context("missing --template")?),
        _ => Ok(()),
    }
}

fn handle_plan(as_json: bool, input: crate::args::CommandInput) -> Result<()> {
    let template = resolve_template(input.template_ref.as_deref(), input.interactive)?;
    let variables = resolve_variables(&template.manifest, input.vars.as_deref(), &input.set_values, input.interactive)?;
    let bootstrap = plan_bootstrap(template.manifest.bootstrap.as_ref(), &variables, &input.output)?;
    let overlays = if input.bootstrap_base {
        resolve_overlays(&template.manifest.overlays, &variables)?
    } else {
        Vec::new()
    };
    let raw_plan = harmony_core::plan_generation(&template.path, &input.output, Value::Object(variables), input.force)?;
    let plan = if input.bootstrap_base {
        filter_plan(&overlays, &raw_plan)
    } else {
        raw_plan
    };

    if as_json {
        print_json(&plan_to_json(&plan, bootstrap.as_ref(), input.bootstrap_base))
    } else {
        print_plan(&plan, bootstrap.as_ref(), input.bootstrap_base);
        Ok(())
    }
}

fn handle_apply(input: crate::args::CommandInput) -> Result<()> {
    let template = resolve_template(input.template_ref.as_deref(), input.interactive)?;
    let variables = resolve_variables(&template.manifest, input.vars.as_deref(), &input.set_values, input.interactive)?;
    let bootstrap = plan_bootstrap(template.manifest.bootstrap.as_ref(), &variables, &input.output)?;
    let overlays = if input.bootstrap_base {
        resolve_overlays(&template.manifest.overlays, &variables)?
    } else {
        Vec::new()
    };

    if input.bootstrap_base {
        let bootstrap = bootstrap.as_ref().context("template does not define a bootstrap provider")?;
        println!("\n{}", "Bootstrapping base project...".yellow().bold());
        execute_bootstrap(bootstrap, input.force)?;
    }

    let raw_plan = harmony_core::plan_generation(&template.path, &input.output, Value::Object(variables), input.force)?;
    let plan = if input.bootstrap_base {
        apply_overlays(&overlays, &raw_plan, &input.output)?
    } else {
        raw_plan
    };
    print_plan(&plan, bootstrap.as_ref(), input.bootstrap_base);
    println!("\n{}", "Applying plan...".yellow().bold());
    harmony_core::apply_plan(&plan)?;
    println!("{}", "Success: Project generated!".green().bold());
    
    crate::scripts::run_scripts(&plan, &input.output)?;
    
    Ok(())
}

fn handle_list() -> Result<()> {
    print_templates(&list_local_templates()?);
    Ok(())
}

fn handle_vars(template_ref: &str) -> Result<()> {
    let template = resolve_template_path(template_ref)?;
    print_json(&stub_from_manifest(&template.manifest))
}
