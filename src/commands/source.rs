use std::fs;

use anyhow::{Context, Result};

use crate::cli::{SourceArgs, SourceCommand};
use crate::core::config::Config;
use crate::core::project::Project;

pub fn run(args: &SourceArgs) -> Result<()> {
    let project = discover_project()?;
    let mut config = load_config(&project)?;
    let Some(command) = &args.command else {
        match &config.collection.source {
            Some(path) => println!("{}", path.display()),
            None => println!("no collection source configured"),
        }
        return Ok(());
    };
    match command {
        SourceCommand::Set(args) => {
            let path = if args.path.is_absolute() {
                args.path.clone()
            } else {
                project.root().join(&args.path)
            };
            if !path.is_dir() {
                anyhow::bail!("collection source is not a directory: {}", path.display())
            }
            config.collection.source = Some(path.clone());
            save_config(&project, &config)?;
            println!("source set to {}", path.display());
        }
        SourceCommand::Reset => {
            config.collection.source = None;
            save_config(&project, &config)?;
            println!("collection source reset");
        }
    }
    Ok(())
}

fn discover_project() -> Result<Project> {
    let current = std::env::current_dir().context("could not determine the current directory")?;
    Project::discover(&current).ok_or_else(|| {
        anyhow::anyhow!("no AssetPrompt project found; run ap init in this directory or a parent")
    })
}

fn load_config(project: &Project) -> Result<Config> {
    let text = fs::read_to_string(project.config_path())
        .with_context(|| format!("could not read {}", project.config_path().display()))?;
    let config: Config = serde_yaml::from_str(&text).context("could not parse .ap/config.yaml")?;
    config.validate().context("invalid .ap/config.yaml")?;
    Ok(config)
}

fn save_config(project: &Project, config: &Config) -> Result<()> {
    let text = serde_yaml::to_string(config).context("could not serialize configuration")?;
    fs::write(project.config_path(), text)
        .with_context(|| format!("could not write {}", project.config_path().display()))
}
