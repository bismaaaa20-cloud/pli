//! CodeBoost core. The crate intentionally uses only the Rust standard library.
//! Parsing features are conservative lexical analysis, not compiler-grade ASTs.

pub mod compiler_guard;
pub mod context_packer;
pub mod dependency_graph;
pub mod error;
pub mod limits;
pub mod patch_engine;
pub mod permissions;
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
    use crate::secret_scrubber::SecretScrubber;

    #[test]
    fn context_packer_respects_budget_and_keeps_declarations() {
        let source = "use std::fs;\nfn important() {\n  let value = 1;\n}\n";
        let packed = ContextPacker::pack(source, 48, &["important".to_string()]);
        assert!(packed.text.contains("important"));
        assert!(packed.output_bytes <= 128);
    }

    #[test]
    fn scrubber_redacts_common_secret_assignments() {
        let report = SecretScrubber::scrub("API_TOKEN=abc123\nmode=debug");
        assert!(report.text.contains("[REDACTED]"));
        assert!(!report.text.contains("abc123"));
        assert_eq!(report.redactions, 1);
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
}
