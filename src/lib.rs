//! Compute version hash (SHA-256) of a Rust project.
//!
//! # Example in `build.rs`
//! ```
//! use hashver::Version;
//!
//! fn main() {
//!   let hash = Version::from_project(".").unwrap();
//!   println!("cargo:rustc-env=VERSION_HASH={}", hash);
//! }
//! ```
//! In program code `env!("VERSION_HASH")` will return hash.

use sha2::{Digest, Sha256};
use std::path::Path;
use walkdir::WalkDir;

/// Project hash-version (SHA-256).
#[derive(Debug)]
pub struct Version(String);

impl Version {
    /// Constructs version from hash.
    pub fn new(hash: impl Into<String>) -> Self {
        Version(hash.into())
    }

    /// Computes version of project root.
    /// Hashing the following files:
    /// * `Cargo.toml`
    /// * `Cargo.lock`
    /// * All files inside the `src/` folder
    pub fn from_project(root: impl AsRef<Path>) -> std::io::Result<Self> {
        let root = root.as_ref();
        let mut hasher = Sha256::new();

        // 1. Adding Cargo.toml
        let cargo_toml = root.join("Cargo.toml");
        if cargo_toml.exists() {
            let data = std::fs::read(&cargo_toml)?;
            hasher.update(&data);
        }

        // 2. Adding Cargo.lock
        let cargo_lock = root.join("Cargo.lock");
        if cargo_lock.exists() {
            let data = std::fs::read(&cargo_lock)?;
            hasher.update(&data);
        }

        // 3. Adding files in src/
        let src_dir = root.join("src");
        if src_dir.exists() {
            let mut entries: Vec<_> = WalkDir::new(&src_dir)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
                .collect();

            entries.sort_by_key(|e| e.path().to_path_buf());

            for entry in entries {
                let data = std::fs::read(&entry.path())?;
                hasher.update(&data);
            }
        }

        let hash = hasher.finalize();
        Ok(Version(hex::encode(hash)))
    }

    /// Returns hash string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
