use crate::permissions::{require_approval, Approval};
use crate::recovery::Recovery;
use crate::workspace::Workspace;
use crate::{CodeBoostError, Limits, Result};

pub struct PatchResult {
    pub backup_path: String,
    pub changed_bytes: usize,
}

pub struct PatchEngine;

impl PatchEngine {
    fn normalize(line: &str) -> String {
        line.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn replace_unique(source: &str, expected: &str, replacement: &str) -> Result<String> {
        if expected.is_empty() {
            return Err(CodeBoostError::new("Expected text cannot be empty"));
        }
        let exact_count = source.match_indices(expected).count();
        if exact_count == 1 {
            return Ok(source.replacen(expected, replacement, 1));
        }
        if exact_count > 1 {
            return Err(CodeBoostError::new("Patch rejected: exact match is ambiguous"));
        }

        if expected.contains('\n') {
            return Err(CodeBoostError::new("Patch rejected: multi-line fuzzy matching is disabled"));
        }
        let wanted = Self::normalize(expected);
        let matches: Vec<&str> = source.lines().filter(|line| Self::normalize(line) == wanted).collect();
        if matches.len() != 1 {
            return Err(CodeBoostError::new(if matches.is_empty() {
                "Patch rejected: no unique exact or fuzzy match"
            } else {
                "Patch rejected: fuzzy match is ambiguous"
            }));
        }
        Ok(source.replacen(matches[0], replacement, 1))
    }

    pub fn apply_file(
        workspace: &Workspace,
        relative: &str,
        expected: &str,
        replacement: &str,
        limits: &Limits,
        approval: Approval,
    ) -> Result<PatchResult> {
        Self::apply_file_checked(workspace, relative, expected, replacement, limits, approval, |_| Ok(()))
    }

    /// Applies a patch, snapshots the original, then restores it if the supplied validator fails.
    pub fn apply_file_checked<F>(
        workspace: &Workspace,
        relative: &str,
        expected: &str,
        replacement: &str,
        limits: &Limits,
        approval: Approval,
        validate: F,
    ) -> Result<PatchResult>
    where
        F: FnOnce(&str) -> Result<()>,
    {
        require_approval(approval, "file patch")?;
        if expected.len().saturating_add(replacement.len()) > limits.max_patch_bytes {
            return Err(CodeBoostError::new("Patch exceeds configured byte limit"));
        }
        let before = workspace.read_text(relative, limits.max_file_bytes)?;
        let after = Self::replace_unique(&before, expected, replacement)?;
        let backup_path = Recovery::snapshot(workspace, relative, limits.max_file_bytes)?;
        workspace.write_atomic(relative, &after)?;

        if let Err(validation_error) = validate(&after) {
            return match Recovery::restore(
                workspace, relative, &backup_path, Approval::Granted, limits.max_file_bytes
            ) {
                Ok(()) => Err(CodeBoostError::new(format!(
                    "Post-patch validation failed; original file restored: {validation_error}"
                ))),
                Err(rollback_error) => Err(CodeBoostError::new(format!(
                    "Validation failed ({validation_error}); automatic rollback also failed ({rollback_error}). Backup: {backup_path}"
                ))),
            };
        }

        Ok(PatchResult {
            backup_path,
            changed_bytes: before.len().abs_diff(after.len()),
        })
    }
}
