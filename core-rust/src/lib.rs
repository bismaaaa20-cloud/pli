#![forbid(unsafe_code)]

//! CodeBoost core. The crate intentionally uses only the Rust standard library.
//! Parsing features are conservative lexical analysis, not compiler-grade ASTs.

pub mod compiler_guard;
pub mod context_packer;
pub mod dependency_graph;
pub mod error;
pub mod impact;
pub mod limits;
pub mod patch_engine;
pub mod permissions;
pub mod preflight;
pub mod recovery;
pub mod resource_manager;
pub mod secret_scrubber;
pub mod workspace;

pub use error::{CodeBoostError, Result};
pub use limits::Limits;

#[cfg(test)]
mod tests {
    use crate::context_packer::ContextPacker;
    use crate::dependency_graph::DependencyGraph;
    use crate::impact::ImpactAnalyzer;
    use crate::patch_engine::PatchEngine;
    use crate::preflight::{PreflightLinter, Severity};
    use crate::secret_scrubber::SecretScrubber;

    #[test]
    fn context_packer_keeps_focus_within_budget() {
        let source = "use std::fs;\nfn important() {\n  let value = 1;\n}\n";
        let packed = ContextPacker::pack(source, 48, &["important".to_string()]);
        assert!(packed.text.contains("important"));
        assert!(packed.output_bytes <= 48);
    }

    #[test]
    fn patch_engine_rejects_ambiguous_matches() {
        let source = "let count = 1;\nlet count = 1;\n";
        assert!(PatchEngine::replace_unique(source, "let count = 1;", "let count = 2;").is_err());
    }

    #[test]
    fn patch_engine_accepts_one_unique_whitespace_shift() {
        let source = "    let count   = 1;\n";
        let patched = PatchEngine::replace_unique(source, "let count = 1;", "let count = 2;").unwrap();
        assert!(patched.contains("let count = 2;"));
    }

    #[test]
    fn scrubber_redacts_tokens_and_emails() {
        let report = SecretScrubber::scrub("API_TOKEN=abc123\ncontact=person@example.com\nmode=debug");
        assert!(report.text.contains("[REDACTED]"));
        assert!(report.text.contains("[REDACTED_EMAIL]"));
        assert!(!report.text.contains("abc123"));
        assert!(!report.text.contains("person@example.com"));
        assert_eq!(report.redactions, 2);
    }

    #[test]
    fn scrubber_redacts_bearer_authorization() {
        let report = SecretScrubber::scrub("Authorization: Bearer example-secret");
        assert!(!report.text.contains("example-secret"));
        assert!(report.text.contains("[REDACTED]"));
    }

    #[test]
    fn graph_finds_python_module_imports() {
        let files = vec![
            ("main.py".to_string(), "from helper import run\n".to_string()),
            ("helper.py".to_string(), "def run(): pass\n".to_string()),
        ];
        let graph = DependencyGraph::analyze(&files);
        assert!(graph.edges.iter().any(|e| e.from == "main.py" && e.to == "helper.py"));
    }

    #[test]
    fn preflight_flags_dynamic_execution() {
        let findings = PreflightLinter::analyze("sample.py", "result = eval(user_input)  \n");
        assert!(findings.iter().any(|f| f.rule == "dynamic-execution"));
        assert!(findings.iter().any(|f| f.rule == "trailing-whitespace"));
    }

    #[test]
    fn preflight_flags_possible_secrets() {
        let findings = PreflightLinter::analyze("config.py", "API_TOKEN = 'not-real'");
        assert!(findings.iter().any(|f| f.severity == Severity::High));
    }

    #[test]
    fn impact_report_includes_dependents_and_api_change() {
        let files = vec![
            ("client.rs".to_string(), "use crate::service;".to_string()),
            ("service.rs".to_string(), "pub fn old_api() {}".to_string()),
        ];
        let graph = DependencyGraph::analyze(&files);
        let report = ImpactAnalyzer::analyze(
            "service.rs",
            "pub fn old_api() {}",
            "pub fn new_api() {}",
            &graph,
        );
        assert!(report.public_api_changed);
        assert!(report.dependent_files.contains(&"client.rs".to_string()));
        assert!(report.unified_diff.contains("-pub fn old_api() {}"));
    }
}
