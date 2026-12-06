# CodeBoost v0.4.0

CodeBoost is a local-first coding assistant core with a compact Rust engine, conservative resource limits, workspace boundaries, and documented Claude skill workflows. This branch is the development line; `main` stays the stable project entry point.

## Project structure

- `core-rust/`: dependency-free Rust core and CLI.
- `skills/codeboost/`: six specialist skills plus the integrated `all-in-one` skill.
- `skills/legacy/`: migration notes for the v0.3.0 guides.
- `CUSTOM-INSTRUCTIONS.md`: instructions for a Claude Project.
- `.github/workflows/ci.yml`: automated formatting, test, build, and package checks.

## Build and use

Install Rust 1.70 or newer, then run from the repository root:

```sh
cargo test --workspace --offline
cargo build --workspace --offline
cargo run -p codeboost-core -- --help
```

CLI commands: `init`, `scan`, `context`, `check`, `graph`, `impact`, `run`, `test`, `build`, `rollback`, and `bridge`. Arbitrary shell execution through `run` is deliberately disabled. `test`, `build`, and project `cargo check` require the explicit `--approve-execution` flag because they may execute build scripts or test code.

Examples:

```sh
cargo run -p codeboost-core -- init
cargo run -p codeboost-core -- scan
cargo run -p codeboost-core -- context core-rust/src/lib.rs ContextPacker
cargo run -p codeboost-core -- graph
cargo run -p codeboost-core -- impact core-rust/src/lib.rs old-lib.rs
cargo run -p codeboost-core -- test --approve-execution
```

## Engine components

- **Workspace protection:** relative paths only, canonicalized boundary checks, symlink checks, and bounded file reads. Filesystem race resistance is not guaranteed.
- **Resource manager:** task admission limit with RAII release; conservative defaults and a low-resource profile. It does not measure a host's physical RAM/CPU.
- **Context packer:** line-aware selection for imports, declarations, and focus terms. This is not a full compiler AST or true zero-copy implementation.
- **Patch engine:** exact match first; one-line whitespace-tolerant fallback only when unique; ambiguous changes are rejected. The checked API snapshots before writing and restores on validator failure.
- **Recovery:** snapshots before patching and explicit rollback.
- **Pre-flight linter:** lightweight lexical checks for trailing whitespace, unfinished markers, dynamic execution, and possible secrets. It is not a substitute for language-specific static analysis.
- **Compiler guard:** fixed toolchain commands, timeouts, no shell-string execution, and explicit approval for project builds/tests.
- **Secret scrubber:** heuristic key/value and partial email redaction. Phone numbers, names, and all PII are not comprehensively detected.
- **Dependency graph:** conservative imports for Python, Rust, and JavaScript-family code, with Mermaid export. It is not a complete parser.
- **Impact analysis:** compact unified diff, public-signature comparison, and direct dependents discovered by the current lexical graph.

## Safety model

Workspace files are untrusted input. CodeBoost does not silently run arbitrary shell commands, does not bundle a compiler, and does not enable network access by default. Toolchain commands are restricted to fixed argument lists. Review any patch and scrubber output; heuristic detection is not a security guarantee. Backups may contain original unredacted files, so keep `.codeboost/backups/` private and exclude it from commits.

## Compatibility and migration

The v0.3.0 package archive is retained separately in the project Library, but its source files have not yet been merged file-for-file into this branch. The v0.4.0 CLI retains the previously documented command names, while behavior-level parity with every v0.3.0 command/module remains an audit item. Do not treat this branch as a verified drop-in replacement until parity tests pass.

The previous guide names `unit-testing`, `documentation`, and `database-migrations` remain under `skills/legacy/`. v0.4.0 adds specialist workflows and the all-in-one entry point.

## Distribution and verification

The package script enforces a maximum source ZIP size of 204,800 bytes. GitHub Actions packages the source archive and uploads it as a workflow artifact. The latest passing run is linked in the repository Actions page; use an artifact from a successful run.

At the verified checkpoint, 6 Rust tests passed and the source ZIP measured 28,629 bytes. The follow-up linter/impact additions are newer commits and must pass their own CI run before being considered verified.

## Host integration

The Rust crate is a local library and CLI, not a hosted service. Claude Web instructions do not grant Claude local filesystem or terminal access. A desktop/IDE host adapter must explicitly launch the CLI and expose the needed capabilities.
