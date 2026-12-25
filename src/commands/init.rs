use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::cli::InitArgs;
use crate::core::config::Config;
use crate::core::project::Project;

pub fn run(args: InitArgs) -> Result<()> {
    let root = std::env::current_dir().context("could not determine the current directory")?;
    let project = Project::at(root);
    let ap_dir = project.ap_dir();

    if ap_dir.exists() && !args.force {
        anyhow::bail!(
            "{} already exists; use --force to fill missing project files without overwriting user data",
            ap_dir.display()
        );
    }

    fs::create_dir_all(ap_dir.join("assets"))
        .with_context(|| format!("could not create {}", ap_dir.join("assets").display()))?;
    fs::create_dir_all(ap_dir.join("cache"))
        .with_context(|| format!("could not create {}", ap_dir.join("cache").display()))?;

    let project_name = args
        .name
        .or_else(|| {
            project
                .root()
                .file_name()
                .map(|value| value.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "my-project".to_owned());
    let config = Config::default_for(project_name, args.destination_root);
    config
        .validate()
        .context("default configuration is invalid")?;

    write_if_missing(
        &ap_dir.join("config.yaml"),
        &serde_yaml::to_string(&config).context("could not serialize default configuration")?,
        args.force,
    )?;
    write_if_missing(
        &ap_dir.join("context.md"),
        "# Project Context\n\n",
        args.force,
    )?;
    write_if_missing(
        &ap_dir.join("AGENT_INSTRUCTIONS.md"),
        "# AssetPrompt Instructions\n\nUse `ap new` to create asset specifications.\n",
        args.force,
    )?;

    println!(
        "initialized AssetPrompt project at {}",
        project.root().display()
    );
    Ok(())
}

fn write_if_missing(path: &Path, contents: &str, force: bool) -> Result<()> {
    if force && path.exists() {
        return Ok(());
    }
    fs::write(path, contents).with_context(|| format!("could not write {}", path.display()))?;
    Ok(())
}
