# CodeBoost v0.4.0

CodeBoost is a local-first coding assistant core with a compact Rust engine, conservative resource limits, workspace boundaries, and documented Claude skill workflows. This branch is the development line; `main` stays the stable project entry point.

## Project structure

- `core-rust/`: dependency-free Rust core and CLI.
- `skills/codeboost/`: six specialist skills plus the integrated `all-in-one` skill.
- `skills/legacy/`: migration guides retained from v0.3.0.
- `CUSTOM-INSTRUCTIONS.md`: instructions for a Claude Project.
- `.github/workflows/ci.yml`: automated formatting, tests, build, and package checks.

## Build and use

Install Rust 1.70 or newer, then run from the repository root:

```sh
cargo test --workspace --offline
cargo build --workspace --offline
cargo run -p codeboost-core -- --help
```

CLI commands: `init`, `scan`, `context`, `check`, `graph`, `impact`, `run`, `test`, `build`, `rollback`, and `bridge`. Arbitrary shell execution through `run` is deliberately disabled. `test`, `build`, and project `cargo check` require `--approve-execution` because they may execute build scripts or test code.

Examples:

```sh
cargo run -p codeboost-core -- init
cargo run -p codeboost-core -- scan
cargo run -p codeboost-core -- context core-rust/src/lib.rs ContextPacker
cargo run -p codeboost-core -- graph
cargo run -p codeboost-core -- impact core-rust/src/lib.rs old-lib.rs
cargo run -p codeboost-core -- test --approve-execution
```

## Engine features

- **Workspace protection:** relative paths only, canonicalized boundary checks, symlink checks, and bounded reads. Filesystem race resistance is not guaranteed.
- **Resource manager:** bounded task admission and a low-resource profile. It does not measure a host's physical RAM/CPU.
- **Context packer:** line-aware selection for imports, declarations, and focus terms. This is not a full AST parser or true zero-copy implementation.
- **Patch engine:** unique exact match first; one-line whitespace-tolerant fallback only when unique; ambiguous patches are rejected. Checked patching snapshots and restores if validation fails.
- **Recovery:** snapshots before patching and explicit rollback.
- **Pre-flight linter:** lexical checks for whitespace, unfinished markers, dynamic execution, and possible secrets. Not a substitute for language-specific static analysis.
- **Compiler guard:** fixed toolchain commands, timeouts, no shell-string execution, and explicit approval for project builds/tests.
- **Secret scrubber:** heuristic key/value and partial email redaction. Phone numbers, names, and all PII are not comprehensively detected.
- **Dependency graph:** conservative imports for Python, Rust, and JavaScript-family code, with Mermaid export. Not a complete parser.
- **Impact analysis:** compact diff, public-signature comparison, and direct dependents from the current lexical graph.

## Safety

Workspace files are untrusted input. CodeBoost does not silently run arbitrary shell commands, does not bundle a compiler, and does not enable network access by default. Backups may contain original unredacted files; `.codeboost/backups/` is excluded from Git. Review patches and scrubber output; heuristic detection is not a security guarantee.

## v0.3.0 compatibility

The v0.3.0 archive is retained separately in the project Library, but its source has not yet been merged file-for-file into this branch. The v0.4.0 CLI retains documented command names, but behavior-level parity with every v0.3.0 module and command is not yet verified. See `MIGRATION-V0.3.md`. Do not treat this as a verified drop-in replacement until that audit and parity tests are complete.

The previous guides `unit-testing`, `documentation`, and `database-migrations` remain under `skills/legacy/`. The seven new CodeBoost skills are in `skills/codeboost/`.

## Distribution and verification

The source packager enforces a 204,800-byte ZIP ceiling. GitHub Actions checks Rust formatting, tests, build, packaging syntax, and package size, then uploads the source ZIP.

The latest completed GitHub Actions run verified the current source checkpoint: 12 Rust tests passed; Rust formatting, CLI build, Python packager syntax, and source packaging all succeeded. The generated ZIP measured 32,729 bytes (about 32 KB), below the 204,800-byte ceiling. The workflow artifact is attached to run #42. Further edits must pass CI again before being called verified.

## Host integration

The Rust crate is a local library and CLI, not a hosted service. Claude Web instructions do not grant local filesystem or terminal access. A desktop/IDE host adapter must explicitly launch the CLI and expose the needed capabilities.
