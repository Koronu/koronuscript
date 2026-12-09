use std::path::{Path, PathBuf};

use crate::error::KoronuError;

pub const EXTENSION: &str = "kst";

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub content: String,
}

impl SourceFile {
    /// Library search directories for `import`, in order:
    /// 1. `<script dir>/lib` (when the interpreter knows the script location)
    /// 2. `$KORONUSCRIPT_LIB` (custom directory)
    /// 3. `lib/` and `./lib/` relative to the current working directory
    /// 4. system-wide install locations used by `install.sh`
    pub fn lib_search_dirs(base: Option<&Path>) -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(b) = base {
            dirs.push(b.join("lib"));
        }
        if let Ok(env_dir) = std::env::var("KORONUSCRIPT_LIB") {
            if !env_dir.is_empty() {
                dirs.push(PathBuf::from(env_dir));
            }
        }
        dirs.push(PathBuf::from("lib"));
        dirs.push(PathBuf::from("./lib"));
        dirs.push(PathBuf::from("/usr/local/share/koronuscript/lib"));
        dirs.push(PathBuf::from(
            "/data/data/com.termux/files/usr/share/koronuscript/lib",
        ));
        dirs
    }

    pub fn load_lib(name: &str, base: Option<&Path>) -> Result<Self, KoronuError> {
        let mut tried = Vec::new();
        for dir in Self::lib_search_dirs(base) {
            let p = dir.join(format!("{}.kst", name));
            if p.exists() {
                return Self::load(&p);
            }
            tried.push(p.display().to_string());
        }
        Err(KoronuError::Runtime(format!(
            "library '{}' not found (searched: {})",
            name,
            tried.join(", ")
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
