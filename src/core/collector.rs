use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};

use super::config::Config;
use super::manifest::{sha256_file, Manifest, ManifestEntry};
use super::project::Project;
use super::registry::{self, AssetRecord};
use crate::validators;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwritePolicy {
    False,
    Ask,
    True,
}

impl OverwritePolicy {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "false" => Ok(Self::False),
            "ask" => Ok(Self::Ask),
            "true" => Ok(Self::True),
            _ => anyhow::bail!("overwrite must be false, ask, or true; found {value}"),
        }
    }
}

#[derive(Debug)]
struct PlannedImport {
    source: PathBuf,
    destination: PathBuf,
    record: AssetRecord,
}

pub fn collect(
    project: &Project,
    config: &Config,
    source: &Path,
    policy: OverwritePolicy,
    move_files: bool,
    dry_run: bool,
    yes: bool,
) -> Result<()> {
    if !source.is_dir() {
        anyhow::bail!("collection source is not a directory: {}", source.display())
    }
    let records = registry::load(project)?;
    let files = scan(source, config.collection.recursive)?;
    let plan = make_plan(project, config, &records, &files)?;
    let conflicts = plan
        .iter()
        .filter(|item| item.destination.is_file())
        .collect::<Vec<_>>();
    preview(&plan, &files, &conflicts);
    if !conflicts.is_empty() {
        if policy == OverwritePolicy::False {
            anyhow::bail!(
                "collection has {} existing destination conflict(s); use overwrite=true",
                conflicts.len()
            )
        }
        if policy == OverwritePolicy::Ask && !yes {
            anyhow::bail!(
                "collection has conflicts; pass --yes with overwrite=ask or choose overwrite=true"
            )
        }
    }
    if dry_run {
        return Ok(());
    }
    import_plan(
        project,
        plan,
        policy == OverwritePolicy::True || yes,
        move_files,
    )
}

fn scan(source: &Path, recursive: bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    scan_into(source, recursive, &mut files)?;
    files.sort();
    Ok(files)
}

fn scan_into(directory: &Path, recursive: bool, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(directory)
        .with_context(|| format!("could not scan source {}", directory.display()))?
    {
        let entry = entry.context("could not read source entry")?;
        let path = entry.path();
        if path.is_dir() && recursive {
            scan_into(&path, recursive, files)?;
        } else if path.is_file() && !is_partial(&path) {
            files.push(path);
        }
    }
    Ok(())
}

fn is_partial(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| {
            matches!(
                value.to_ascii_lowercase().as_str(),
                "crdownload" | "part" | "tmp"
            )
        })
}

fn make_plan(
    project: &Project,
    config: &Config,
    records: &[AssetRecord],
    files: &[PathBuf],
) -> Result<Vec<PlannedImport>> {
    let mut matched = Vec::new();
    let mut used = HashMap::<String, PathBuf>::new();
    for record in records {
        let exact = if config.matching.exact_filename {
            files
                .iter()
                .filter(|path| file_name(path) == record.spec.frontmatter.output.filename)
                .cloned()
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let aliases = if config.matching.aliases {
            files
                .iter()
                .filter(|path| {
                    record
                        .spec
                        .frontmatter
                        .asset
                        .aliases
                        .iter()
                        .any(|alias| file_name(path) == *alias)
                })
                .cloned()
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let candidates = if !exact.is_empty() { exact } else { aliases };
        let candidates = if candidates.is_empty() {
            files
                .iter()
                .filter(|path| {
                    let name = file_name(path);
                    let stem = Path::new(&name)
                        .file_stem()
                        .and_then(|value| value.to_str())
                        .unwrap_or_default();
                    stem == record.spec.frontmatter.id || properties_match(path, record)
                })
                .cloned()
                .collect::<Vec<_>>()
        } else {
            candidates
        };
        if candidates.len() > 1 {
            let paths = candidates
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            anyhow::bail!(
                "ambiguous match for {}: {} candidates ({paths})",
                record.spec.frontmatter.asset.name,
                candidates.len()
            )
        }
        if let Some(source) = candidates.into_iter().next() {
            let report = validators::validate_path(&record.extension, &source, &record.spec)?;
            if !report.errors.is_empty() {
                anyhow::bail!(
                    "validation failed for {}: {}",
                    source.display(),
                    report.errors.join("; ")
                )
            }
            let key = source.to_string_lossy().into_owned();
            if used.insert(key, source.clone()).is_some() {
                anyhow::bail!(
                    "one source file matches multiple assets: {}",
                    source.display()
                )
            }
            matched.push(PlannedImport {
                source,
                destination: registry::output_path(project, &record.spec),
                record: record.clone(),
            });
        }
    }
    let mut destinations = HashMap::new();
    for item in &matched {
        if destinations
            .insert(item.destination.clone(), true)
            .is_some()
        {
            anyhow::bail!("multiple assets resolve to {}", item.destination.display())
        }
    }
    Ok(matched)
}

fn import_plan(
    project: &Project,
    plan: Vec<PlannedImport>,
    overwrite: bool,
    move_files: bool,
) -> Result<()> {
    let mut imported = Vec::new();
    let mut backups = Vec::new();
    let mut temp_files = Vec::new();
    let result = (|| {
        let mut manifest = Manifest::load(&project.ap_dir().join("manifest.yaml"))?;
        for (index, item) in plan.iter().enumerate() {
            let parent = item.destination.parent().unwrap_or(project.root());
            fs::create_dir_all(parent)
                .with_context(|| format!("could not create {}", parent.display()))?;
            let temp =
                item.destination
                    .with_extension(format!("ap-tmp-{}-{}", std::process::id(), index));
            fs::copy(&item.source, &temp).with_context(|| {
                format!(
                    "could not stage {} to {}",
                    item.source.display(),
                    temp.display()
                )
            })?;
            temp_files.push(temp.clone());
            if sha256_file(&item.source)? != sha256_file(&temp)? {
                anyhow::bail!("checksum verification failed for {}", item.source.display())
            }
            if item.destination.is_file() {
                if !overwrite {
                    anyhow::bail!("destination already exists: {}", item.destination.display())
                }
                let backup = item.destination.with_extension(format!(
                    "ap-backup-{}-{}",
                    std::process::id(),
                    index
                ));
                fs::rename(&item.destination, &backup)?;
                backups.push((item.destination.clone(), backup));
            }
            fs::rename(&temp, &item.destination)
                .with_context(|| format!("could not finalize {}", item.destination.display()))?;
            imported.push(item.destination.clone());
            let checksum = sha256_file(&item.destination)?;
            manifest.assets.insert(
                item.record.spec.frontmatter.id.clone(),
                ManifestEntry {
                    asset_id: item.record.spec.frontmatter.id.clone(),
                    spec_path: item.record.spec_path.clone(),
                    output_path: item.destination.clone(),
                    collected_date: now(),
                    sha256: checksum,
                    validation_result: "valid".to_owned(),
                    spec_version: item.record.spec.frontmatter.ap_version,
                },
            );
        }
        manifest.save(&project.ap_dir().join("manifest.yaml"))?;
        if move_files {
            for item in &plan {
                let source_checksum = sha256_file(&item.source)?;
                let destination_checksum = sha256_file(&item.destination)?;
                if source_checksum != destination_checksum {
                    anyhow::bail!(
                        "checksum verification failed before moving {}",
                        item.source.display()
                    )
                }
            }
            for item in &plan {
                fs::remove_file(&item.source).with_context(|| {
                    format!("could not remove source {}", item.source.display())
                })?;
            }
        }
        for (_, backup) in &backups {
            fs::remove_file(backup)?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        for temp in temp_files {
            let _ = fs::remove_file(temp);
        }
        for destination in imported {
            let _ = fs::remove_file(destination);
        }
        for (destination, backup) in backups {
            let _ = fs::rename(backup, destination);
        }
        return Err(error);
    }
    println!("collected {} asset(s)", plan.len());
    Ok(())
}

fn preview(plan: &[PlannedImport], files: &[PathBuf], conflicts: &[&PlannedImport]) {
    println!("matched: {}", plan.len());
    for item in plan {
        println!(
            "  {} -> {}",
            item.source.display(),
            item.destination.display()
        );
    }
    let matched = plan
        .iter()
        .map(|item| &item.source)
        .collect::<std::collections::HashSet<_>>();
    println!(
        "unmatched: {}",
        files.iter().filter(|file| !matched.contains(file)).count()
    );
    if !conflicts.is_empty() {
        println!("conflicts: {}", conflicts.len());
        for item in conflicts {
            println!("  {}", item.destination.display());
        }
    }
}

fn properties_match(path: &Path, record: &AssetRecord) -> bool {
    let Some(requirements) = record.spec.frontmatter.requirements.as_ref() else {
        return false;
    };
    let Some(width) = requirements
        .get("width")
        .and_then(serde_yaml::Value::as_u64)
    else {
        return false;
    };
    let Some(height) = requirements
        .get("height")
        .and_then(serde_yaml::Value::as_u64)
    else {
        return false;
    };
    image::image_dimensions(path)
        .map(|(actual_width, actual_height)| {
            u64::from(actual_width) == width && u64::from(actual_height) == height
        })
        .unwrap_or(false)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |value| value.to_string_lossy().into_owned())
}

fn now() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or_else(|_| "0".to_owned(), |value| value.as_secs().to_string())
}
