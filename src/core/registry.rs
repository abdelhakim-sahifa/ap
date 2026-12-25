use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::manifest::{sha256_file, Manifest};
use super::project::Project;
use super::spec::Spec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Collected,
    Invalid,
    Changed,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Collected => "collected",
            Self::Invalid => "invalid",
            Self::Changed => "changed",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AssetRecord {
    pub spec: Spec,
    pub spec_path: PathBuf,
    pub extension: String,
    pub status: Status,
}

pub fn load(project: &Project) -> Result<Vec<AssetRecord>> {
    let mut paths = Vec::new();
    collect_specs(&project.root().join("assets"), &mut paths)?;
    paths.sort();
    let manifest = Manifest::load(&project.ap_dir().join("manifest.yaml"))?;
    paths
        .into_iter()
        .map(|path| {
            let spec = Spec::from_file(&path)?;
            let extension = path
                .file_name()
                .and_then(|value| value.to_str())
                .and_then(|value| value.strip_prefix("prompt."))
                .and_then(|value| value.strip_suffix(".ap"))
                .unwrap_or("unknown")
                .to_owned();
            let status = status_for(&spec, &manifest);
            Ok(AssetRecord {
                spec,
                spec_path: path,
                extension,
                status,
            })
        })
        .collect()
}

fn collect_specs(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory)
        .with_context(|| format!("could not read asset directory {}", directory.display()))?
    {
        let entry = entry.context("could not read asset directory entry")?;
        let path = entry.path();
        if path.is_dir() {
            collect_specs(&path, paths)?;
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("prompt.") && name.ends_with(".ap"))
        {
            paths.push(path);
        }
    }
    Ok(())
}

fn status_for(spec: &Spec, manifest: &Manifest) -> Status {
    let output =
        Path::new(&spec.frontmatter.output.directory).join(&spec.frontmatter.output.filename);
    if !output.is_file() {
        return Status::Pending;
    }
    let Some(entry) = manifest.assets.get(&spec.frontmatter.id) else {
        return Status::Changed;
    };
    match sha256_file(&output) {
        Ok(checksum) if checksum == entry.sha256 => Status::Collected,
        Ok(_) => Status::Changed,
        Err(_) => Status::Invalid,
    }
}

pub fn find<'a>(records: &'a [AssetRecord], filename: &str) -> Option<&'a AssetRecord> {
    records.iter().find(|record| {
        record.spec.frontmatter.asset.name == filename
            || record.spec.frontmatter.output.filename == filename
            || record
                .spec_path
                .file_name()
                .and_then(|value| value.to_str())
                == Some(filename)
    })
}

#[cfg(test)]
mod tests {
    use super::Status;

    #[test]
    fn status_names_are_stable() {
        assert_eq!(Status::Pending.as_str(), "pending");
        assert_eq!(Status::Collected.as_str(), "collected");
        assert_eq!(Status::Invalid.as_str(), "invalid");
        assert_eq!(Status::Changed.as_str(), "changed");
    }
}
