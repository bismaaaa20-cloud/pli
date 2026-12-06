# Changelog

## 0.4.1 - development

### Changed
- One skill (`codeboost`) replaces six specialist skills, `all-in-one`, and three legacy guides. Deep checklists moved to on-demand `reference.md`.
- `CUSTOM-INSTRUCTIONS.md` cut to a short pointer to avoid duplicating the skill every message.
- CI: skill size/shape check, Node 24 action versions, package name read from `manifest.json`.

## 0.4.0 - development

### Added
- Rust workspace and standard-library-only core.
- Workspace path protections, bounded reads, resource admission, approval gates, and snapshot rollback.
- Context selection, ambiguity-safe patching, heuristic secret scrubbing, compiler guard, and lightweight dependency graph.
- CLI command names retained for init, scan, context, check, run, test, build, rollback, and bridge.
- Claude skill framework, specialist workflows, all-in-one workflow, and CI pipeline.

### Compatibility notes
- v0.3.0 command names are represented, but complete file-for-file parity is not yet verified.
- Context packing is lexical and line-aware, not full AST parsing and not true zero-copy.
- Secret/PII detection is heuristic and must be reviewed.
