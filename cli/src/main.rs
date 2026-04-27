mod app;
mod args;
mod output;
mod prompt;
mod spring;
mod templates;
mod values;

fn main() -> anyhow::Result<()> {
    app::run()
}
