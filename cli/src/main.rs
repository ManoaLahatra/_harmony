mod app;
mod args;
mod bootstrap;
mod output;
mod overlay;
mod prompt;
mod scripts;
mod templates;
mod values;

fn main() -> anyhow::Result<()> {
    app::run()
}
