use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_yaml::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecFrontmatter {
    pub ap_version: u32,
    pub id: String,
    pub asset: Asset,
    pub output: Output,
    pub tags: Vec<String>,
    pub extends: Option<String>,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub requirements: Option<serde_yaml::Value>,
    #[serde(default)]
    pub validation: Option<serde_yaml::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub name: String,
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub directory: PathBuf,
    pub filename: String,
}

#[derive(Debug, Clone)]
pub struct Spec {
    pub frontmatter: SpecFrontmatter,
    pub body: String,
}

impl Spec {
    pub fn from_text(text: &str) -> Result<Self> {
        // Specs are commonly edited on Windows. Normalize line endings before
        // looking for the frontmatter delimiters so CRLF remains valid UTF-8
        // text rather than becoming a parser-specific format error.
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let remainder = text.strip_prefix("---\n").ok_or_else(|| {
            anyhow::anyhow!("spec must start with YAML frontmatter delimiter `---`")
        })?;
        let (yaml, body) = remainder.split_once("\n---").ok_or_else(|| {
            anyhow::anyhow!("spec is missing the closing YAML frontmatter delimiter `---`")
        })?;
        let frontmatter: SpecFrontmatter =
            serde_yaml::from_str(yaml).context("invalid spec frontmatter")?;
        validate_schema(&frontmatter)?;
        Ok(Self {
            frontmatter,
            body: body.trim_start_matches(['\r', '\n']).to_owned(),
        })
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("could not read spec {}", path.display()))?;
        Self::from_text(&text).with_context(|| format!("invalid spec {}", path.display()))
    }

    pub fn template(extension: &str, filename: &str, directory: &Path) -> Self {
        let body = match extension {
            "png" | "jpg" | "jpeg" | "webp" | "svg" => "## Purpose\n\n## Visual Description\n\n## Art Direction\n\n## Composition\n\n## Constraints\n\n",
            "mp3" | "wav" => "## Purpose\n\n## Sound Description\n\n## Mood\n\n## Constraints\n\n",
            _ => "## Purpose\n\n## Requirements\n\n## Constraints\n\n",
        };
        Self {
            frontmatter: SpecFrontmatter {
                ap_version: 1,
                id: new_id(),
                asset: Asset {
                    name: filename.to_owned(),
                    aliases: Vec::new(),
                },
                output: Output {
                    directory: directory.to_path_buf(),
                    filename: filename.to_owned(),
                },
                tags: Vec::new(),
                extends: None,
                variant: None,
                requirements: template_requirements(extension),
                validation: template_validation(extension),
            },
            body: body.to_owned(),
        }
    }

    pub fn render(&self) -> String {
        let yaml = serde_yaml::to_string(&self.frontmatter).unwrap_or_default();
        format!("---\n{yaml}---\n\n{}", self.body)
    }
}

fn template_requirements(extension: &str) -> Option<Value> {
    let yaml = match extension {
        "png" | "jpg" | "jpeg" | "webp" => "width: null\nheight: null\ntransparency: null\n",
        "svg" => "viewbox: null\nmax_size_kb: null\n",
        "mp3" | "wav" => "duration_seconds: null\nsample_rate: null\nchannels: null\n",
        "pdf" => "pages:\n  min: null\n  max: null\n",
        "json" => "schema: null\n",
        "txt" => "max_size_kb: null\n",
        _ => return None,
    };
    serde_yaml::from_str(yaml).ok()
}

fn template_validation(extension: &str) -> Option<Value> {
    match extension {
        "png" | "jpg" | "jpeg" | "webp" => {
            serde_yaml::from_str("dimensions: exact\nformat: exact\n").ok()
        }
        _ => None,
    }
}

fn validate_schema(frontmatter: &SpecFrontmatter) -> Result<()> {
    let extension = frontmatter
        .output
        .filename
        .rsplit_once('.')
        .map_or("", |(_, value)| value)
        .to_ascii_lowercase();
    let allowed = match extension.as_str() {
        "png" | "jpg" | "jpeg" | "webp" => &["width", "height", "transparency"][..],
        "svg" => &["viewbox", "max_size_kb"][..],
        "mp3" | "wav" => &["duration_seconds", "sample_rate", "channels"][..],
        "pdf" => &["pages"][..],
        "json" => &["schema"][..],
        "txt" => &["max_size_kb"][..],
        _ => &[][..],
    };
    if let Some(requirements) = &frontmatter.requirements {
        validate_keys(requirements, allowed, "requirements")?;
        if matches!(extension.as_str(), "mp3" | "wav" | "pdf") {
            let nested = if extension == "pdf" {
                "pages"
            } else {
                "duration_seconds"
            };
            if let Some(value) = requirements.get(nested).filter(|value| !value.is_null()) {
                validate_keys(value, &["min", "max"], nested)?;
            }
        }
    }
    if let Some(validation) = &frontmatter.validation {
        validate_keys(validation, &["dimensions", "format"], "validation")?;
        if let Some(value) = validation.get("dimensions").and_then(Value::as_str) {
            if !matches!(value, "exact" | "min" | "none") {
                anyhow::bail!("validation.dimensions must be exact, min, or none")
            }
        }
        if let Some(value) = validation.get("format").and_then(Value::as_str) {
            if value != "exact" && value != "none" && value != extension {
                anyhow::bail!("validation.format must be exact, none, or `{extension}`")
            }
        }
    }
    Ok(())
}

fn validate_keys(value: &Value, allowed: &[&str], field: &str) -> Result<()> {
    let Value::Mapping(map) = value else {
        anyhow::bail!("{field} must be a YAML mapping")
    };
    for key in map.keys() {
        let Some(key) = key.as_str() else {
            anyhow::bail!("{field} contains a non-string field name")
        };
        if !allowed.contains(&key) {
            anyhow::bail!("unknown field `{key}` in {field}")
        }
    }
    Ok(())
}

pub fn split_filename(filename: &str) -> Result<(String, String)> {
    let path = Path::new(filename);
    if path.file_name().and_then(|value| value.to_str()) != Some(filename) {
        anyhow::bail!("filename must be a single filename, not a path: {filename}")
    }
    let (stem, extension) = filename
        .rsplit_once('.')
        .ok_or_else(|| anyhow::anyhow!("filename must include an extension: {filename}"))?;
    if stem.is_empty() || extension.is_empty() {
        anyhow::bail!("filename must have a non-empty name and extension: {filename}")
    }
    Ok((extension.to_ascii_lowercase(), filename.to_owned()))
}

fn new_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let value = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    format!("ast_{value:x}")
}

#[cfg(test)]
mod tests {
    use super::{split_filename, Spec};
    use std::path::Path;

    #[test]
    fn renders_image_template_with_persisted_destination() {
        let spec = Spec::template("png", "logo.png", Path::new("assets/png/logo"));
        let text = spec.render();
        assert!(text.contains("filename: logo.png"));
        assert!(text.contains("## Visual Description"));
    }

    #[test]
    fn rejects_paths_as_filenames() {
        assert!(split_filename("nested/logo.png").is_err());
    }

    #[test]
    fn rejects_unknown_common_and_type_specific_fields() {
        let common = "---\nap_version: 1\nid: ast_test\nasset:\n  name: logo.png\n  aliases: []\noutput:\n  directory: assets/png/logo\n  filename: logo.png\ntags: []\nextends: null\nextra: true\n---\n";
        assert!(Spec::from_text(common).is_err());

        let typed = "---\nap_version: 1\nid: ast_test\nasset:\n  name: logo.png\n  aliases: []\noutput:\n  directory: assets/png/logo\n  filename: logo.png\ntags: []\nextends: null\nrequirements:\n  unsupported: true\n---\n";
        assert!(Spec::from_text(typed).is_err());
    }
}
