# CodeBoost v0.4.1 architecture

```text
Claude Project / compatible host
        |
        | instructions and explicit tool calls
        v
Host adapter (not bundled or assumed)
        |
        v
CodeBoost CLI / Rust core
  |-- Workspace boundary
  |-- Resource manager
  |-- Context packer
  |-- Patch engine
  |-- Secret scrubber
  |-- Dependency graph
  |-- Compiler guard
  |-- Recovery / rollback
```

## Runtime model
The Rust crate is a local library and CLI, not a hosted service. Claude Web instructions do not grant Claude local filesystem or terminal access. A desktop/IDE host adapter must explicitly launch the CLI and expose the needed capabilities.

## Context pipeline
The current packer ranks lines using imports, declarations, and user focus terms. It preserves selected lines within a byte budget. It is not a compiler AST and the name Zero-Copy AST Context Packer remains a future optimization requirement, not a claim about this implementation.

## Change pipeline
1. The host selects a workspace-relative file and expected text.
2. The patch engine attempts a unique exact replacement.
3. A whitespace-normalized one-line fallback is allowed only if exactly one candidate exists.
4. Ambiguous or multi-line fuzzy matches are rejected.
5. A snapshot is made before the write.
6. The host can restore the snapshot through an explicit rollback request.

## Validation pipeline
The compiler guard probes installed toolchains and exposes fixed Cargo commands with timeouts. It does not interpolate arbitrary shell strings. Builds/tests can still execute project build scripts or test code, which is why explicit approval is required.

## Resource model
Defaults cap file bytes, context bytes, patch bytes, file count, concurrent tasks, process time, and retained backups. The host may choose a lower-resource profile. The crate does not infer the device's actual RAM/CPU characteristics automatically.
