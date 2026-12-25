mod cli;
mod commands;
mod core;
mod validators;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();
    let result: Result<()> = match cli.command {
        Commands::Init(args) => commands::init::run(args),
        Commands::New(args) => commands::spec::new(&args),
        Commands::Add(args) => commands::spec::add(&args),
        Commands::Instructions(args) => commands::instructions::run(&args),
        Commands::List(args) => commands::registry::list(&args),
        Commands::Show(args) => commands::registry::show(&args),
        Commands::Status => commands::registry::status(),
        Commands::Remove(args) => commands::registry::remove(&args),
        Commands::Source(args) => commands::source::run(&args),
        Commands::Collect(args) => commands::collect::run(&args),
        Commands::Check => commands::check::run(),
    };

    if let Err(error) = result {
        eprintln!("error: {error:#}");
        let message = format!("{error:#}");
        let usage_or_config = [
            "no AssetPrompt project found",
            "invalid .ap/config.yaml",
            "could not parse .ap/config.yaml",
            "filename must",
            "destination escapes",
            "-p requires",
            "unknown group",
            "ambiguous match",
        ];
        std::process::exit(
            if usage_or_config.iter().any(|value| message.contains(value)) {
                2
            } else {
                1
            },
        );
    }
}
