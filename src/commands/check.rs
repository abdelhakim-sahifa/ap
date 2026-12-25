use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::core::config::Config;
use crate::core::project::Project;
use crate::core::registry;
use crate::validators;

pub fn run() -> Result<()> {
    let project = discover_project()?;
    let _config = load_config(&project)?;
    let records = registry::load(&project)?;
    let mut errors = Vec::new();
    let mut ids = HashMap::new();
    let mut outputs = HashMap::new();
    for record in &records {
        if ids
            .insert(record.spec.frontmatter.id.clone(), &record.spec_path)
            .is_some()
        {
            errors.push(format!(
                "duplicate asset id in {}",
                record.spec_path.display()
            ));
        }
        let output = output_path(&project, record);
        if let Some(previous) = outputs.insert(output.clone(), &record.spec_path) {
            errors.push(format!(
                "duplicate output {} in {} and {}",
                output.display(),
                previous.display(),
                record.spec_path.display()
            ));
        }
        if !output.is_file() {
            errors.push(format!(
                "{}: output file does not exist: {}",
                record.spec_path.display(),
                output.display()
            ));
            continue;
        }
        match validators::validate_path(&record.extension, &output, &record.spec) {
            Ok(report) => {
                for message in report.errors {
                    errors.push(format!("{}: {message}", record.spec_path.display()));
                }
                for warning in report.warnings {
                    eprintln!("check warning {}: {warning}", record.spec_path.display());
                }
            }
            Err(error) => errors.push(format!("{}: {error}", record.spec_path.display())),
        }
    }
    if errors.is_empty() {
        println!("check passed: {} asset(s)", records.len());
        Ok(())
    } else {
        for error in errors {
            eprintln!("check: {error}");
        }
        anyhow::bail!("check failed")
    }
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

fn output_path(project: &Project, record: &registry::AssetRecord) -> std::path::PathBuf {
    let directory = Path::new(&record.spec.frontmatter.output.directory);
    let directory = if directory.is_absolute() {
        directory.to_path_buf()
    } else {
        project.root().join(directory)
    };
    directory.join(&record.spec.frontmatter.output.filename)
}
