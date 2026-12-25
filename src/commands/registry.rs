use std::fs;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::cli::{AssetArgs, ListArgs, RemoveArgs};
use crate::core::config::Config;
use crate::core::project::Project;
use crate::core::registry::{self, AssetRecord, Status};

pub fn list(args: &ListArgs) -> Result<()> {
    let project = discover_project()?;
    let config = load_config(&project)?;
    let records = filtered_records(&project, args, &config)?;
    if args.json {
        let items: Vec<ListItem> = records.iter().map(ListItem::from).collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&items).context("could not serialize list")?
        );
        return Ok(());
    }
    println!(
        "{:<24} {:<8} {:<36} {:<28} STATUS",
        "NAME", "EXT", "SPEC PATH", "DESTINATION"
    );
    for record in records {
        println!(
            "{:<24} {:<8} {:<36} {:<28} {}",
            record.spec.frontmatter.asset.name,
            record.extension,
            record.spec_path.display(),
            record.spec.frontmatter.output.directory.display(),
            record.status.as_str()
        );
    }
    Ok(())
}

pub fn show(args: &AssetArgs) -> Result<()> {
    let project = discover_project()?;
    let records = registry::load(&project)?;
    let record = registry::find(&records, &args.filename)
        .ok_or_else(|| anyhow::anyhow!("no registered asset matches {}", args.filename))?;
    let text = fs::read_to_string(&record.spec_path)
        .with_context(|| format!("could not read {}", record.spec_path.display()))?;
    print!("{text}");
    Ok(())
}

pub fn status() -> Result<()> {
    let project = discover_project()?;
    let _config = load_config(&project)?;
    let records = registry::load(&project)?;
    let mut pending = 0;
    let mut collected = 0;
    let mut invalid = 0;
    let mut changed = 0;
    for record in &records {
        match record.status {
            Status::Pending => pending += 1,
            Status::Collected => collected += 1,
            Status::Invalid => invalid += 1,
            Status::Changed => changed += 1,
        }
    }
    println!("pending: {pending}");
    println!("collected: {collected}");
    println!("invalid: {invalid}");
    println!("changed: {changed}");
    for record in records {
        println!(
            "{} [{}]",
            record.spec.frontmatter.asset.name,
            record.status.as_str()
        );
    }
    Ok(())
}

pub fn remove(args: &RemoveArgs) -> Result<()> {
    if !args.yes {
        anyhow::bail!("removing a registration requires --yes")
    }
    let project = discover_project()?;
    let records = registry::load(&project)?;
    let record = registry::find(&records, &args.filename)
        .ok_or_else(|| anyhow::anyhow!("no registered asset matches {}", args.filename))?;
    fs::remove_file(&record.spec_path)
        .with_context(|| format!("could not remove spec {}", record.spec_path.display()))?;
    println!(
        "removed registration {}",
        record.spec.frontmatter.asset.name
    );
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

fn filtered_records(
    project: &Project,
    args: &ListArgs,
    config: &Config,
) -> Result<Vec<AssetRecord>> {
    let records = registry::load(project)?;
    if args.pending && args.collected {
        anyhow::bail!("--pending and --collected cannot be used together")
    }
    if let Some(group) = &args.group {
        let extensions = config
            .groups
            .get(group)
            .ok_or_else(|| anyhow::anyhow!("unknown group {}", group))?;
        return Ok(records
            .into_iter()
            .filter(|record| extensions.iter().any(|value| value == &record.extension))
            .filter(|record| status_matches(record.status, args))
            .collect());
    }
    Ok(records
        .into_iter()
        .filter(|record| {
            args.extension
                .as_ref()
                .is_none_or(|value| value.eq_ignore_ascii_case(&record.extension))
        })
        .filter(|record| status_matches(record.status, args))
        .collect())
}

fn status_matches(status: Status, args: &ListArgs) -> bool {
    (!args.pending || status == Status::Pending) && (!args.collected || status == Status::Collected)
}

#[derive(Debug, Serialize)]
struct ListItem {
    name: String,
    extension: String,
    spec_path: String,
    destination: String,
    status: &'static str,
}

impl From<&AssetRecord> for ListItem {
    fn from(record: &AssetRecord) -> Self {
        Self {
            name: record.spec.frontmatter.asset.name.clone(),
            extension: record.extension.clone(),
            spec_path: record.spec_path.display().to_string(),
            destination: record
                .spec
                .frontmatter
                .output
                .directory
                .display()
                .to_string(),
            status: record.status.as_str(),
        }
    }
}
