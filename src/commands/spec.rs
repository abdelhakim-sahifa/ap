use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::cli::{AddArgs, SpecArgs};
use crate::core::config::Config;
use crate::core::paths::project_relative;
use crate::core::project::Project;
use crate::core::registry;
use crate::core::spec::{self, Spec};

pub fn new(args: &SpecArgs) -> Result<()> {
    let project = discover_project()?;
    let config = load_config(&project)?;
    let (extension, filename) = spec::split_filename(&args.filename)?;
    let directory = resolve_destination(
        &project,
        &config,
        &extension,
        &filename,
        args.in_dir.as_deref(),
        args.absolute_dir.as_deref(),
    )?;
    let spec_directory = project
        .ap_dir()
        .join("assets")
        .join(&extension)
        .join(stem(&filename));
    write_spec(&spec_directory, &directory, &extension, &filename, false)
}

pub fn add(args: &AddArgs) -> Result<()> {
    let project = discover_project()?;
    let config = load_config(&project)?;
    let (extension, filename) = spec::split_filename(&args.filename)?;
    let directory = resolve_explicit_destination(
        &project,
        args.in_dir.as_deref(),
        args.absolute_dir.as_deref(),
    )?;
    let spec_directory = project
        .ap_dir()
        .join("assets")
        .join(&extension)
        .join(stem(&filename));
    let records = registry::load(&project)?;
    if let Some(record) = registry::find(&records, &filename) {
        if !args.yes {
            anyhow::bail!("asset is already registered; pass --yes to update its destination")
        }
        let mut spec = record.spec.clone();
        spec.frontmatter.output.directory = directory;
        fs::write(&record.spec_path, spec.render())
            .with_context(|| format!("could not update {}", record.spec_path.display()))?;
        println!("updated {}", record.spec_path.display());
        return Ok(());
    }
    let _ = config;
    write_spec(&spec_directory, &directory, &extension, &filename, true)
}

fn discover_project() -> Result<Project> {
    let current = std::env::current_dir().context("could not determine the current directory")?;
    Project::discover(&current).ok_or_else(|| {
        anyhow::anyhow!("no AssetPrompt project found; run `ap init` in this directory or a parent")
    })
}

fn load_config(project: &Project) -> Result<Config> {
    let text = fs::read_to_string(project.config_path())
        .with_context(|| format!("could not read {}", project.config_path().display()))?;
    let config: Config = serde_yaml::from_str(&text).context("could not parse .ap/config.yaml")?;
    config.validate().context("invalid .ap/config.yaml")?;
    Ok(config)
}

fn resolve_destination(
    project: &Project,
    config: &Config,
    extension: &str,
    _filename: &str,
    in_dir: Option<&Path>,
    absolute_dir: Option<&Path>,
) -> Result<PathBuf> {
    if in_dir.is_some() || absolute_dir.is_some() {
        return resolve_explicit_destination(project, in_dir, absolute_dir);
    }
    let group = config.groups.iter().find_map(|(name, extensions)| {
        extensions
            .iter()
            .any(|value| value.eq_ignore_ascii_case(extension))
            .then_some(name)
    });
    let subfolder = config
        .destinations
        .map
        .get(extension)
        .or_else(|| group.and_then(|name| config.destinations.map.get(name)))
        .cloned()
        .unwrap_or_else(|| extension.to_owned());
    let directory = if subfolder == "none" {
        project.root().join(&config.destinations.root)
    } else {
        project
            .root()
            .join(&config.destinations.root)
            .join(subfolder)
    };
    Ok(directory)
}

fn resolve_explicit_destination(
    project: &Project,
    in_dir: Option<&Path>,
    absolute_dir: Option<&Path>,
) -> Result<PathBuf> {
    if let Some(path) = absolute_dir {
        if !path.is_absolute() {
            anyhow::bail!("-p requires an absolute destination directory")
        }
        return Ok(path.to_path_buf());
    }
    let path = in_dir.ok_or_else(|| anyhow::anyhow!("--in is required for `ap add`"))?;
    project_relative(project.root(), path)
}

fn write_spec(
    spec_directory: &Path,
    output_directory: &Path,
    extension: &str,
    filename: &str,
    is_add: bool,
) -> Result<()> {
    fs::create_dir_all(spec_directory).with_context(|| {
        format!(
            "could not create spec directory {}",
            spec_directory.display()
        )
    })?;
    let spec_path = spec_directory.join(format!("prompt.{extension}.ap"));
    if spec_path.exists() {
        if is_add {
            anyhow::bail!(
                "asset is already registered at {}; destination updates are not implemented yet",
                spec_path.display()
            )
        }
        anyhow::bail!("spec already exists: {}", spec_path.display())
    }
    let spec = Spec::template(extension, filename, output_directory);
    fs::write(&spec_path, spec.render())
        .with_context(|| format!("could not write {}", spec_path.display()))?;
    println!("created {}", spec_path.display());
    Ok(())
}

fn stem(filename: &str) -> &str {
    filename
        .rsplit_once('.')
        .map_or(filename, |(value, _)| value)
}
