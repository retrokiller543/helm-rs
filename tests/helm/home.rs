//! An isolated Helm home so a test never reads or writes the user's own Helm configuration.

use std::fs;
use std::path::{Path, PathBuf};

use helm_rs::cli::Cli;
use helm_rs::{GlobalOptions, Helm};
use tempfile::TempDir;

/// The command fixtures directory.
pub fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/commands")
}

/// A temporary `HELM_CONFIG_HOME`, `HELM_CACHE_HOME` and `HELM_DATA_HOME`.
pub struct Home {
    /// The directory that holds all three; deleted on drop.
    pub dir: TempDir,
}

impl Home {
    /// An empty home.
    pub fn new() -> Self {
        Self {
            dir: TempDir::new().expect("temp dir"),
        }
    }

    /// The `HELM_CONFIG_HOME`.
    pub fn config(&self) -> PathBuf {
        self.dir.path().join("config")
    }

    /// The `HELM_CACHE_HOME`.
    pub fn cache(&self) -> PathBuf {
        self.dir.path().join("cache")
    }

    /// The `HELM_DATA_HOME`.
    pub fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    /// Helm 4 running against this home only.
    pub async fn helm(&self) -> Helm<Cli> {
        let options = GlobalOptions {
            config_home: Some(self.config()),
            cache_home: Some(self.cache()),
            data_home: Some(self.data()),
            ..GlobalOptions::default()
        };

        Helm::detect()
            .await
            .expect("helm 4 on PATH")
            .with_options(options)
    }
}

/// Copies `from` to `to`, creating the parent directories.
pub fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to.parent().expect("parent")).expect("mkdir");
    fs::copy(from, to).expect("copy");
}

/// Copies the files of a directory (not recursively) into `to`.
pub fn copy_dir(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).expect("read dir") {
        let path = entry.expect("entry").path();

        copy(&path, &to.join(path.file_name().expect("name")));
    }
}
