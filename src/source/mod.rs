use std::path::{Path, PathBuf};

use crate::error::KoronuError;

pub const EXTENSION: &str = "kst";

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub content: String,
}

impl SourceFile {
    pub fn load_lib(name: &str) -> Result<Self, KoronuError> {
        let candidates = [
            PathBuf::from(format!("lib/{}.kst", name)),
            PathBuf::from(format!("./lib/{}.kst", name)),
        ];
        for p in &candidates {
            if p.exists() {
                return Self::load(p);
            }
        }
        Err(KoronuError::Runtime(format!(
            "library '{}' not found (looked in lib/{}.kst)",
            name, name
        )))
    }

    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, KoronuError> {
        let path = path.as_ref().to_path_buf();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();

        if ext != EXTENSION {
            return Err(KoronuError::InvalidExtension(ext));
        }

        let content = std::fs::read_to_string(&path).map_err(|e| KoronuError::Io {
            path: path.display().to_string(),
            source: e,
        })?;

        Ok(Self { path, content })
    }
}
