use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};

pub fn project_relative(root: &Path, path: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        anyhow::bail!(
            "path must be relative to the project root: {}",
            path.display()
        )
    }
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        anyhow::bail!("destination escapes the project root: {}", path.display())
    }
    let root = fs::canonicalize(root)
        .with_context(|| format!("could not resolve project root {}", root.display()))?;
    let candidate = root.join(path);
    let mut existing = candidate.clone();
    while !existing.exists() {
        if !existing.pop() {
            anyhow::bail!("could not resolve destination {}", candidate.display())
        }
    }
    let existing = fs::canonicalize(&existing)
        .with_context(|| format!("could not resolve destination {}", existing.display()))?;
    if !existing.starts_with(&root) {
        anyhow::bail!("destination escapes the project root: {}", path.display())
    }
    Ok(candidate)
}
