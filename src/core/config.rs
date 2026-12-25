use std::collections::HashSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const CONFIG_FILE: &str = "config.yaml";

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config version must be 1, found {0}")]
    UnsupportedVersion(u32),
    #[error("collection.mode must be either `copy` or `move`")]
    InvalidMode,
    #[error("collection.overwrite must be `false`, `ask`, or `true`")]
    InvalidOverwrite,
    #[error("extension `{extension}` appears in groups `{first}` and `{second}`")]
    DuplicateGroupExtension {
        extension: String,
        first: String,
        second: String,
    },
    #[error("matching.ai_assisted must be false in v1")]
    AiAssistedNotSupported,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    pub project: ProjectConfig,
    pub collection: CollectionConfig,
    pub destinations: DestinationsConfig,
    #[serde(default)]
    pub groups: std::collections::BTreeMap<String, Vec<String>>,
    pub matching: MatchingConfig,
    pub output: OutputConfig,
}

impl Config {
    pub fn default_for(name: String, destination_root: PathBuf) -> Self {
        Self {
            version: 1,
            project: ProjectConfig { name },
            collection: CollectionConfig::default(),
            destinations: DestinationsConfig {
                root: destination_root,
                map: std::collections::BTreeMap::new(),
            },
            groups: std::collections::BTreeMap::new(),
            matching: MatchingConfig::default(),
            output: OutputConfig::default(),
        }
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.version != 1 {
            return Err(ConfigError::UnsupportedVersion(self.version));
        }
        if !matches!(self.collection.mode.as_str(), "copy" | "move") {
            return Err(ConfigError::InvalidMode);
        }
        if !matches!(self.collection.overwrite.as_str(), "false" | "ask" | "true") {
            return Err(ConfigError::InvalidOverwrite);
        }
        if self.matching.ai_assisted {
            return Err(ConfigError::AiAssistedNotSupported);
        }

        let mut seen = HashSet::new();
        for (group, extensions) in &self.groups {
            for extension in extensions {
                if let Some(first) = seen.replace(extension.clone()) {
                    return Err(ConfigError::DuplicateGroupExtension {
                        extension: extension.clone(),
                        first,
                        second: group.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionConfig {
    pub source: Option<PathBuf>,
    pub mode: String,
    pub recursive: bool,
    pub overwrite: String,
}

impl Default for CollectionConfig {
    fn default() -> Self {
        Self {
            source: None,
            mode: "copy".to_owned(),
            recursive: true,
            overwrite: "ask".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationsConfig {
    pub root: PathBuf,
    pub map: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchingConfig {
    pub exact_filename: bool,
    pub aliases: bool,
    pub ai_assisted: bool,
}

impl Default for MatchingConfig {
    fn default() -> Self {
        Self {
            exact_filename: true,
            aliases: true,
            ai_assisted: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputConfig {
    pub show_preview: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self { show_preview: true }
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, ConfigError};
    use std::path::PathBuf;

    #[test]
    fn rejects_extensions_in_multiple_groups() {
        let mut config = Config::default_for("test".to_owned(), PathBuf::from("assets"));
        config
            .groups
            .insert("images".to_owned(), vec!["png".to_owned()]);
        config
            .groups
            .insert("web".to_owned(), vec!["png".to_owned()]);

        assert!(matches!(
            config.validate(),
            Err(ConfigError::DuplicateGroupExtension { .. })
        ));
    }

    #[test]
    fn rejects_unknown_configuration_fields() {
        let text = "version: 1\nproject:\n  name: test\n  extra: true\ncollection:\n  source: null\n  mode: copy\n  recursive: true\n  overwrite: ask\ndestinations:\n  root: assets\n  map: {}\ngroups: {}\nmatching:\n  exact_filename: true\n  aliases: true\n  ai_assisted: false\noutput:\n  show_preview: true\n";
        assert!(serde_yaml::from_str::<Config>(text).is_err());
    }
}
