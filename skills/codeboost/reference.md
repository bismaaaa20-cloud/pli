# CodeBoost reference (read only the section for the chosen mode)

## Build (TDD)
- Turn the requirement into observable behavior plus edge cases.
- Write the smallest test that fails; confirm it fails for the expected reason.
- Write minimal code to pass; run related tests; refactor only while green.
- Add negative, boundary, timeout/limit, and rollback/cleanup tests. A test that was not run is not a pass.

## Debug
- Capture exact error, stack trace, version, environment, recent changes, repro steps. Reduce to the smallest repro without deleting evidence.
- Trace from the first wrong state, not the final exception. List competing hypotheses with evidence.
- Check races, stale state, invalid input, resource exhaustion, platform-specific paths.
- Add a regression test with the minimal fix; no unrelated refactors. Re-run targeted tests, then the relevant suite.
- Report: repro, root cause, patch, test, results, residual risk.

## Refactor
- Record current behavior, public contracts, known bugs. Add characterization tests for uncovered behavior.
- One small reversible step per diff; never mix in feature work.
- Compare public APIs, serialized data, config, errors, and hot paths before and after.
- No speculative abstractions or new dependencies without clear value. Breaking changes need explicit approval.

## Security
- Define assets, attacker capabilities, trust boundaries.
- Trace untrusted data to: filesystem (traversal, symlinks), command execution, network (SSRF), deserialization, secrets, authz, races, denial of service, prompt injection.
- Confirm protections live in the core/backend, not only in UI or instructions.
- Rank by impact and exploitability. Cite file/line only when verified. Separate confirmed vulnerabilities from hardening ideas. A clean audit is not proof of safety.
- Report: finding, severity, path, evidence, fix, regression test. Redact live secrets.

## Design (API / architecture)
- List consumers, runtime limits, data shapes, error modes, compatibility needs. Mark unknowns instead of guessing.
- Sketch components and data flow (text or Mermaid) with trust boundaries.
- Define contracts: names, types, pre/postconditions, stable distinct errors (invalid input, denied, unavailable, timeout, internal), limits, idempotency, versioning.
- Compare at least two designs on complexity, performance, security, portability, upkeep. Recommend the smallest that meets confirmed requirements.
- Give migration steps with compatibility checkpoints and rollback. Keep secrets out of URLs, logs, examples.
