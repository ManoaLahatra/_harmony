mod command;
mod context;
mod spring_initializr;

use std::path::Path;

use anyhow::Result;
use harmony_core::model::TemplateBootstrap;
use serde_json::{Map, Value};

pub use context::BootstrapPlan;

pub fn plan_bootstrap(
    bootstrap: Option<&TemplateBootstrap>,
    values: &Map<String, Value>,
    output: &Path,
) -> Result<Option<BootstrapPlan>> {
    match bootstrap {
        Some(TemplateBootstrap::SpringInitializr(config)) => {
            spring_initializr::plan(config, values, output).map(Some)
        }
        Some(TemplateBootstrap::Command(config)) => command::plan(config, values, output).map(Some),
        None => Ok(None),
    }
}

pub fn execute_bootstrap(plan: &BootstrapPlan, force: bool) -> Result<()> {
    match plan {
        BootstrapPlan::SpringInitializr(spec) => spring_initializr::execute(spec, force),
        BootstrapPlan::Command(spec) => command::execute(spec, force),
    }
}
