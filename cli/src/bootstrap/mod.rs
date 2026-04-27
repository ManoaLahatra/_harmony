mod command;
mod context;
mod spring_initializr;

use std::path::Path;

use anyhow::{Context, Result};
use harmony_core::model::TemplateBootstrap;
use serde_json::{Map, Value};

pub use context::BootstrapPlan;

pub fn plan_bootstrap(
    bootstrap: Option<&TemplateBootstrap>,
    values: &Map<String, Value>,
    output: &Path,
) -> Result<Option<BootstrapPlan>> {
    match bootstrap {
        Some(config) if config.kind == "spring-initializr" => {
            let options = parse_options::<spring_initializr::SpringInitializrBootstrap>(config)?;
            spring_initializr::plan(&options, values, output).map(Some)
        }
        Some(config) if config.kind == "command" => {
            let options = parse_options::<command::CommandBootstrap>(config)?;
            command::plan(&options, values, output).map(Some)
        }
        Some(config) => anyhow::bail!("unsupported bootstrap provider `{}`", config.kind),
        None => Ok(None),
    }
}

pub fn execute_bootstrap(plan: &BootstrapPlan, force: bool) -> Result<()> {
    match plan {
        BootstrapPlan::SpringInitializr(spec) => spring_initializr::execute(spec, force),
        BootstrapPlan::Command(spec) => command::execute(spec, force),
    }
}

fn parse_options<T>(bootstrap: &TemplateBootstrap) -> Result<T>
where
    T: serde::de::DeserializeOwned,
{
    serde_json::from_value(Value::Object(bootstrap.options.clone()))
        .with_context(|| format!("invalid bootstrap config for `{}`", bootstrap.kind))
}
