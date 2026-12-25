use std::fs;

use anyhow::{Context, Result};

use crate::cli::CollectArgs;
use crate::core::collector::{self, OverwritePolicy};
use crate::core::config::Config;
use crate::core::project::Project;

pub fn run(args: &CollectArgs) -> Result<()> {
    let project = discover_project()?;
    let config = load_config(&project)?;
    let source = args
        .source_override
        .clone()
        .or_else(|| config.collection.source.clone())
        .ok_or_else(|| {
            anyhow::anyhow!("no collection source configured; use ap source set or ap collect -p")
        })?;
    let source = if source.is_absolute() {
        source
    } else {
        project.root().join(source)
    };
    let policy = match args.overwrite.as_deref() {
        Some(value) => OverwritePolicy::parse(value)?,
        None => OverwritePolicy::parse(&config.collection.overwrite)?,
    };
    let move_files = args.move_files || config.collection.mode == "move";
    collector::collect(
        &project,
        &config,
        &source,
        policy,
        move_files,
        args.dry_run,
        args.yes,
    )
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
