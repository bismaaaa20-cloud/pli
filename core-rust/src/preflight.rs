use crate::secret_scrubber::SecretScrubber;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub rule: String,
    pub severity: Severity,
    pub message: String,
}

pub struct PreflightLinter;

impl PreflightLinter {
    /// Lightweight lexical checks only; compiler/type checks remain toolchain-specific.
    pub fn analyze(path: &str, source: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        let todo_marker = ["TO", "DO"].concat();
        let fixme_marker = ["FIX", "ME"].concat();
        let eval_marker = ["ev", "al("].concat();
        let exec_marker = ["ex", "ec("].concat();

        for (index, line) in source.lines().enumerate() {
            let number = index + 1;
            if !line.is_empty() && line.trim_end() != line {
                findings.push(Finding {
                    path: path.to_string(),
                    line: number,
                    rule: "trailing-whitespace".to_string(),
                    severity: Severity::Info,
                    message: "Line has trailing whitespace".to_string(),
                });
            }
            if line.contains(&todo_marker) || line.contains(&fixme_marker) {
                findings.push(Finding {
                    path: path.to_string(),
                    line: number,
                    rule: "unfinished-work".to_string(),
                    severity: Severity::Info,
                    message: "Review unfinished TODO/FIXME marker".to_string(),
                });
            }
            if line.contains(&eval_marker) || line.contains(&exec_marker) {
                findings.push(Finding {
                    path: path.to_string(),
                    line: number,
                    rule: "dynamic-execution".to_string(),
                    severity: Severity::Warning,
                    message: "Dynamic execution call needs manual review".to_string(),
                });
            }
            if SecretScrubber::scrub(line).redactions > 0 {
                findings.push(Finding {
                    path: path.to_string(),
                    line: number,
                    rule: "possible-secret".to_string(),
                    severity: Severity::High,
                    message: "Possible secret or email value; redact and review".to_string(),
                });
            }
        }
        findings
    }
}
