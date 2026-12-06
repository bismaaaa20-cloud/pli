use std::env;
use std::fs;
use std::path::Path;
use std::time::Duration;

use codeboost_core::compiler_guard::{CompilerGuard, Toolchain};
use codeboost_core::context_packer::ContextPacker;
use codeboost_core::dependency_graph::DependencyGraph;
use codeboost_core::impact::ImpactAnalyzer;
use codeboost_core::permissions::Approval;
use codeboost_core::preflight::{PreflightLinter, Severity};
use codeboost_core::recovery::Recovery;
use codeboost_core::workspace::Workspace;
use codeboost_core::{Limits, Result};

fn usage() {
    println!("CodeBoost 0.4.0");
    println!("Commands: init | scan | context FILE [FOCUS...] | check | graph | impact FILE OLD_FILE | run | test | build | rollback FILE BACKUP | bridge");
    println!("Execution commands require --approve-execution.");
}

fn ignored_dir(name: &str) -> bool {
    matches!(name, ".git" | ".codeboost" | "target" | "node_modules" | ".venv" | "__pycache__")
}

fn is_code_file(path: &str) -> bool {
    matches!(
        Path::new(path).extension().and_then(|v| v.to_str()).unwrap_or(""),
        "rs" | "py" | "js" | "jsx" | "ts" | "tsx" | "lua" | "luau"
    )
}

fn scan_dir(root: &Path, current: &Path, output: &mut Vec<String>, limit: usize) -> Result<()> {
    if output.len() >= limit { return Ok(()); }
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_symlink() { continue; }
        if kind.is_dir() {
            if let Some(name) = path.file_name().and_then(|v| v.to_str()) {
                if !ignored_dir(name) { scan_dir(root, &path, output, limit)?; }
            }
        } else if kind.is_file() {
            if let Ok(relative) = path.strip_prefix(root) {
                let relative = relative.to_string_lossy().to_string();
                if is_code_file(&relative) {
                    output.push(relative);
                    if output.len() >= limit { break; }
                }
            }
        }
    }
    Ok(())
}

fn load_code_files(workspace: &Workspace, limits: &Limits) -> Result<Vec<(String, String)>> {
    let mut names = Vec::new();
    scan_dir(workspace.root(), workspace.root(), &mut names, limits.max_files)?;
    let mut files = Vec::new();
    for name in names {
        if let Ok(source) = workspace.read_text(&name, limits.max_file_bytes) {
            files.push((name, source));
        }
    }
    Ok(files)
}

fn require_approval(args: &[String]) -> Approval {
    if args.iter().any(|arg| arg == "--approve-execution") {
        Approval::Granted
    } else {
        Approval::Denied
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("help");
    let current = env::current_dir()?;
    let workspace = Workspace::open(&current)?;
    let limits = Limits::default();

    match command {
        "help" | "--help" | "-h" => usage(),
        "init" => {
            workspace.write_atomic(
                ".codeboost/config.toml",
                "version = \"0.4.0\"\nmax_parallel_tasks = 2\nmax_context_bytes = 65536\n",
            )?;
            println!("Initialized .codeboost/config.toml");
        }
        "scan" => {
            let files = load_code_files(&workspace, &limits)?;
            for (path, _) in &files { println!("{path}"); }
            println!("Scanned {} source files (limit {}).", files.len(), limits.max_files);
        }
        "context" => {
            let file = args.get(1).ok_or_else(|| codeboost_core::CodeBoostError::new("Usage: codeboost context FILE [FOCUS...]"))?;
            let source = workspace.read_text(file, limits.max_file_bytes)?;
            let focus = args.iter().skip(2).filter(|s| !s.starts_with("--")).cloned().collect::<Vec<_>>();
            let packed = ContextPacker::pack_checked(&source, limits.max_context_bytes, &focus)?;
            println!("{}", packed.text);
            eprintln!("Context: {} -> {} bytes; {} lines omitted", packed.input_bytes, packed.output_bytes, packed.omitted_lines);
        }
        "check" => {
            let files = load_code_files(&workspace, &limits)?;
            let mut findings = 0usize;
            for (path, source) in &files {
                for finding in PreflightLinter::analyze(path, source) {
                    findings += 1;
                    println!("{:?}: {}:{} [{}] {}", finding.severity, finding.path, finding.line, finding.rule, finding.message);
                }
            }
            if findings == 0 {
                println!("No heuristic lint findings in {} source files.", files.len());
            } else {
                println!("{findings} heuristic finding(s); review them manually.");
            }
            match CompilerGuard::probe(Toolchain::Rust) {
                Ok(version) => println!("Rust toolchain: {version}"),
                Err(error) => println!("Rust toolchain: unavailable ({error})"),
            }
            match CompilerGuard::probe(Toolchain::Python3) {
                Ok(version) => println!("Python toolchain: {version}"),
                Err(error) => println!("Python toolchain: unavailable ({error})"),
            }
            if require_approval(&args) == Approval::Granted {
                CompilerGuard::cargo_check(&workspace, Duration::from_secs(limits.process_timeout_secs), Approval::Granted)?;
                println!("Cargo check passed.");
            } else {
                println!("No project build was run. Add --approve-execution to run cargo check.");
            }
        }
        "graph" => {
            let files = load_code_files(&workspace, &limits)?;
            let graph = DependencyGraph::analyze(&files);
            print!("{}", graph.to_mermaid());
            eprintln!("{} node(s), {} edge(s); lexical import matching only.", graph.nodes.len(), graph.edges.len());
        }
        "impact" => {
            let file = args.get(1).ok_or_else(|| codeboost_core::CodeBoostError::new("Usage: codeboost impact FILE OLD_VERSION_FILE"))?;
            let old_file = args.get(2).ok_or_else(|| codeboost_core::CodeBoostError::new("Usage: codeboost impact FILE OLD_VERSION_FILE"))?;
            let old = workspace.read_text(old_file, limits.max_file_bytes)?;
            let new = workspace.read_text(file, limits.max_file_bytes)?;
            let files = load_code_files(&workspace, &limits)?;
            let graph = DependencyGraph::analyze(&files);
            let report = ImpactAnalyzer::analyze(file, &old, &new, &graph);
            println!("{}", report.unified_diff);
            println!("Public API changed: {}", report.public_api_changed);
            println!("Removed lines: {}; added lines: {}", report.removed_lines, report.added_lines);
            println!("Dependent files:");
            for dependent in report.dependent_files { println!("- {dependent}"); }
        }
        "run" => {
            return Err(codeboost_core::CodeBoostError::new(
                "Arbitrary shell execution is intentionally disabled. Use a fixed, reviewed toolchain command instead."
            ));
        }
        "test" => {
            CompilerGuard::cargo_test(&workspace, Duration::from_secs(limits.process_timeout_secs), require_approval(&args))?;
            println!("Cargo tests passed.");
        }
        "build" => {
            CompilerGuard::cargo_build(&workspace, Duration::from_secs(limits.process_timeout_secs), require_approval(&args))?;
            println!("Cargo build passed.");
        }
        "rollback" => {
            let file = args.get(1).ok_or_else(|| codeboost_core::CodeBoostError::new("Usage: codeboost rollback FILE BACKUP"))?;
            let backup = args.get(2).ok_or_else(|| codeboost_core::CodeBoostError::new("Usage: codeboost rollback FILE BACKUP"))?;
            Recovery::restore(&workspace, file, backup, Approval::Granted, limits.max_file_bytes)?;
            println!("Restored {file} from {backup}");
        }
        "bridge" => {
            println!("CodeBoost bridge manifest");
            println!("protocol = local-cli");
            println!("workspace_scope = current-directory");
            println!("arbitrary_shell = disabled");
            println!("network = disabled-by-default");
        }
        _ => {
            usage();
            return Err(codeboost_core::CodeBoostError::new(format!("Unknown command: {command}")));
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("CodeBoost error: {error}");
        std::process::exit(1);
    }
}
