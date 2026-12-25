use std::path::{Path, PathBuf};

use crate::core::config::CONFIG_FILE;

#[derive(Debug, Clone)]
pub struct Project {
    root: PathBuf,
}

impl Project {
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn ap_dir(&self) -> PathBuf {
        self.root.join(".ap")
    }

    #[allow(dead_code)]
    pub fn config_path(&self) -> PathBuf {
        self.ap_dir().join(CONFIG_FILE)
    }

    #[allow(dead_code)]
    pub fn discover(start: &Path) -> Option<Self> {
        let mut current = start.to_path_buf();
        loop {
            if current.join(".ap").join(CONFIG_FILE).is_file() {
                return Some(Self::at(current));
            }
            if !current.pop() {
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Project;
    use std::fs;

    #[test]
    fn discovers_project_from_nested_directory() {
        let directory = tempfile::tempdir().expect("tempdir");
        let nested = directory.path().join("one").join("two");
        fs::create_dir_all(&nested).expect("nested directory");
        fs::create_dir_all(directory.path().join(".ap")).expect("ap directory");
        fs::write(directory.path().join(".ap/config.yaml"), "version: 1\n").expect("config");

        let project = Project::discover(&nested).expect("project");
        assert_eq!(project.root(), directory.path());
    }
}
