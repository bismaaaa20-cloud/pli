use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::permissions::{require_approval, Approval};
use crate::workspace::Workspace;
use crate::{CodeBoostError, Result};

pub struct Recovery;

impl Recovery {
    pub fn snapshot(workspace: &Workspace, relative: &str, max_bytes: usize) -> Result<String> {
        let source = workspace.read_text(relative, max_bytes)?;
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| CodeBoostError::new("System clock is before UNIX epoch"))?
            .as_nanos()
            .to_string();
        let backup_path = format!(".codeboost/backups/{id}.bak");
        workspace.write_atomic(&backup_path, &source)?;
        Ok(backup_path)
    }

    pub fn restore(
        workspace: &Workspace,
        relative: &str,
        backup_relative: &str,
        approval: Approval,
        max_bytes: usize,
    ) -> Result<()> {
        require_approval(approval, "rollback")?;
        let backup = Path::new(backup_relative);
        if !backup.starts_with(".codeboost/backups") {
            return Err(CodeBoostError::new("Backup must be inside .codeboost/backups"));
        }
        let content = workspace.read_text(backup, max_bytes)?;
        workspace.write_atomic(relative, &content)
    }

    pub fn prune(workspace: &Workspace, keep: usize) -> Result<usize> {
        let directory = workspace.root().join(".codeboost/backups");
        if !directory.exists() {
            return Ok(0);
        }
        let mut entries = fs::read_dir(&directory)?
            .filter_map(std::result::Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "bak"))
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.metadata().and_then(|m| m.modified()).ok());
        let remove_count = entries.len().saturating_sub(keep);
        for entry in entries.into_iter().take(remove_count) {
            fs::remove_file(entry.path())?;
        }
        Ok(remove_count)
    }
}
