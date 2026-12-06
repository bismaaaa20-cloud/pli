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

        // Fuzzy fallback is intentionally limited to one-line whitespace/indentation changes.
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
        let old_line = matches[0];
        let new_source = source.replacen(old_line, replacement, 1);
        Ok(new_source)
    }

    pub fn apply_file(
        workspace: &Workspace,
        relative: &str,
        expected: &str,
        replacement: &str,
        limits: &Limits,
        approval: Approval,
    ) -> Result<PatchResult> {
        require_approval(approval, "file patch")?;
        if expected.len().saturating_add(replacement.len()) > limits.max_patch_bytes {
            return Err(CodeBoostError::new("Patch exceeds configured byte limit"));
        }
        let before = workspace.read_text(relative, limits.max_file_bytes)?;
        let after = Self::replace_unique(&before, expected, replacement)?;
        let backup_path = Recovery::snapshot(workspace, relative, limits.max_file_bytes)?;
        workspace.write_atomic(relative, &after)?;
        Ok(PatchResult {
            backup_path,
            changed_bytes: before.len().abs_diff(after.len()),
        })
    }
}
