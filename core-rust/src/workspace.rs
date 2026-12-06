use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::{CodeBoostError, Result};

#[derive(Debug, Clone)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = fs::canonicalize(root.as_ref()).map_err(|e| {
            CodeBoostError::new(format!("Cannot open workspace root: {e}"))
        })?;
        if !root.is_dir() {
            return Err(CodeBoostError::new("Workspace root must be a directory"));
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn validate_relative(path: &Path) -> Result<()> {
        if path.as_os_str().is_empty() || path.is_absolute() {
            return Err(CodeBoostError::new("Path must be a non-empty relative path"));
        }
        for component in path.components() {
            match component {
                Component::Normal(_) => {}
                _ => return Err(CodeBoostError::new("Path traversal is not allowed")),
            }
        }
        Ok(())
    }

    pub fn resolve_read(&self, relative: impl AsRef<Path>) -> Result<PathBuf> {
        let relative = relative.as_ref();
        Self::validate_relative(relative)?;
        let candidate = fs::canonicalize(self.root.join(relative))
            .map_err(|e| CodeBoostError::new(format!("Cannot resolve file: {e}")))?;
        if !candidate.starts_with(&self.root) || !candidate.is_file() {
            return Err(CodeBoostError::new("Read path is outside the workspace or not a file"));
        }
        Ok(candidate)
    }

    pub fn resolve_write(&self, relative: impl AsRef<Path>) -> Result<PathBuf> {
        let relative = relative.as_ref();
        Self::validate_relative(relative)?;
        let parent_relative = relative.parent().unwrap_or_else(|| Path::new(""));
        let mut cursor = self.root.clone();

        for component in parent_relative.components() {
            let Component::Normal(part) = component else { continue; };
            cursor.push(part);
            if cursor.exists() {
                let canonical = fs::canonicalize(&cursor)?;
                if !canonical.starts_with(&self.root) || !canonical.is_dir() {
                    return Err(CodeBoostError::new("Write directory escapes the workspace or is not a directory"));
                }
                cursor = canonical;
            } else {
                fs::create_dir(&cursor)?;
                let canonical = fs::canonicalize(&cursor)?;
                if !canonical.starts_with(&self.root) {
                    return Err(CodeBoostError::new("Write directory escapes the workspace"));
                }
                cursor = canonical;
            }
        }

        let name = relative.file_name().ok_or_else(|| CodeBoostError::new("Invalid file name"))?;
        let destination = cursor.join(name);
        if destination.exists() {
            let existing = fs::canonicalize(&destination)?;
            if !existing.starts_with(&self.root) || !existing.is_file() {
                return Err(CodeBoostError::new("Existing destination is not a safe workspace file"));
            }
            return Ok(existing);
        }
        Ok(destination)
    }

    pub fn read_text(&self, relative: impl AsRef<Path>, max_bytes: usize) -> Result<String> {
        let path = self.resolve_read(relative)?;
        let metadata = fs::metadata(&path)?;
        if metadata.len() > max_bytes as u64 {
            return Err(CodeBoostError::new("File exceeds configured size limit"));
        }
        fs::read_to_string(path).map_err(|e| CodeBoostError::new(format!("File is not readable UTF-8: {e}")))
    }

    pub fn write_atomic(&self, relative: impl AsRef<Path>, content: &str) -> Result<()> {
        let path = self.resolve_write(relative)?;
        let temp = path.with_extension(format!("codeboost-tmp-{}", std::process::id()));
        fs::write(&temp, content)?;

        #[cfg(windows)]
        if path.exists() {
            fs::remove_file(&path)?;
        }

        if let Err(error) = fs::rename(&temp, &path) {
            let _ = fs::remove_file(&temp);
            return Err(error.into());
        }
        Ok(())
    }
}
