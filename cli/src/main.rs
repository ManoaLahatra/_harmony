mod app;
mod args;
mod bootstrap;
mod output;
mod prompt;
mod templates;
mod values;

fn main() -> anyhow::Result<()> {
    app::run()
}
