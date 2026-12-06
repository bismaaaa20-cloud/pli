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
        let joined = self.root.join(relative);
        let parent = joined.parent().ok_or_else(|| CodeBoostError::new("Invalid destination"))?;
        fs::create_dir_all(parent)?;
        let canonical_parent = fs::canonicalize(parent)?;
        if !canonical_parent.starts_with(&self.root) {
            return Err(CodeBoostError::new("Write path escapes the workspace"));
        }
        if joined.exists() {
            let existing = fs::canonicalize(&joined)?;
            if !existing.starts_with(&self.root) || !existing.is_file() {
                return Err(CodeBoostError::new("Existing destination is not a safe workspace file"));
            }
            return Ok(existing);
        }
        let name = joined.file_name().ok_or_else(|| CodeBoostError::new("Invalid file name"))?;
        Ok(canonical_parent.join(name))
    }

    pub fn read_text(&self, relative: impl AsRef<Path>, max_bytes: usize) -> Result<String> {
        let path = self.resolve_read(relative)?;
        let metadata = fs::metadata(&path)?;
        if metadata.len() as usize > max_bytes {
            return Err(CodeBoostError::new("File exceeds configured size limit"));
        }
        fs::read_to_string(path).map_err(|e| CodeBoostError::new(format!("File is not readable UTF-8: {e}")))
    }

    pub fn write_atomic(&self, relative: impl AsRef<Path>, content: &str) -> Result<()> {
        let path = self.resolve_write(relative)?;
        let temp = path.with_extension(format!("codeboost-tmp-{}", std::process::id()));
        fs::write(&temp, content)?;
        if path.exists() {
            fs::remove_file(&path)?;
        }
        fs::rename(&temp, &path)?;
        Ok(())
    }
}
