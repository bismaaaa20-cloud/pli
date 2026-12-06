# CodeBoost v0.4.0

CodeBoost is a local-first coding assistant core with a compact Rust engine, conservative resource limits, workspace boundaries, and documented Claude skill workflows. This branch is the development line; `main` stays the stable project entry point.

## Project structure

- `core-rust/`: dependency-free Rust core and CLI.
- `skills/codeboost/`: six specialist skills plus the integrated `all-in-one` skill.
- `skills/legacy/`: migration notes for the v0.3.0 guides.
- `CUSTOM-INSTRUCTIONS.md`: instructions for a Claude Project.
- `.github/workflows/ci.yml`: formatting and test checks.

## Build and use

Install Rust 1.70 or newer, then run from the repository root:

```sh
cargo test --workspace --offline
cargo build --workspace --offline
cargo run -p codeboost-core -- --help
```

CLI compatibility surface: `init`, `scan`, `context`, `check`, `run`, `test`, `build`, `rollback`, and `bridge`. Arbitrary shell execution through `run` is deliberately disabled. `test`, `build`, and project `cargo check` require the explicit `--approve-execution` flag because they may execute build scripts or test code.

Examples:

```sh
cargo run -p codeboost-core -- init
cargo run -p codeboost-core -- scan
cargo run -p codeboost-core -- context core-rust/src/lib.rs ContextPacker
cargo run -p codeboost-core -- test --approve-execution
```

## Implemented engine components

- **Workspace protection:** relative paths only, canonicalized boundary checks, symlink rejection for scans, and bounded file reads.
- **Resource manager:** task admission limit with RAII release; conservative defaults and a low-resource profile.
- **Context packer:** line-aware selection for imports, declarations, and focus terms. It is a lexical heuristic, not a full AST parser or true zero-copy implementation.
- **Patch engine:** exact match first; one-line whitespace-tolerant fallback only when unique; ambiguous changes are rejected.
- **Recovery:** snapshots before patching and explicit rollback.
- **Secret scrubber:** heuristic key/value redaction with warning that coverage is not complete.
- **Compiler guard:** fixed toolchain commands, timeouts, no shell-string execution, and explicit approval for project builds/tests.
- **Dependency graph:** conservative import extraction for Python, Rust, and JavaScript-family source files; not a full language parser.

## Safety model

Workspace files are untrusted input. CodeBoost does not silently run arbitrary shell commands, does not bundle a compiler, and does not enable network access by default. Toolchain commands are restricted to fixed argument lists. Review any patch and scrubber output; heuristic detection is not a security guarantee. Backups may contain the original unredacted file, so keep `.codeboost/backups/` private and exclude it from commits.

## Compatibility and migration

The v0.3.0 package archive is retained separately in the project history, but its source files have not yet been merged file-for-file into this branch. The v0.4.0 CLI preserves the previously documented command names, while behavior-level parity with every v0.3.0 command/module remains an audit item. Do not treat this branch as a verified drop-in replacement until parity tests pass.

The original guides `unit-testing`, `documentation`, and `database-migrations` are preserved as legacy skill guides under `skills/legacy/`. v0.4.0 adds specialist workflows and the all-in-one entry point.

## Resource limits

Defaults are deliberately conservative for lower-powered devices. They are configurable in the core API, but CodeBoost cannot read or control the physical RAM/CPU limits of every host automatically. Platform adapters must pass suitable limits and permissions. The core crate itself has no third-party dependencies.

## Current verification status

The source was authored on branch `codeboost-v0.4.0`. Automated CI is configured, but this branch must not be described as tested until GitHub Actions reports a passing run. The initial implementation is an additive v0.4.0 development scaffold, not a certified production release.
