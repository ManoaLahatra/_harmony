use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    name: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    println!("Hello, {}! Welcome to {{ project_name }}.", args.name);
    Ok(())
}
