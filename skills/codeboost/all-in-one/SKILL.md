---
name: all-in-one
description: Coordinate the CodeBoost specialist workflows from analysis through verified implementation.
---

# CodeBoost All-in-One

This is the integrated entry point. It coordinates the specialist skills; it does not replace or delete them.

## Workflow
1. **System Analysis:** apply system-architecture to map the relevant design, interfaces, and constraints.
2. **Edge Case Detection:** apply security-audit and debugging-root-cause to inspect threats, invalid states, and likely failure paths.
3. **Strategy Summary:** apply api-design and refactoring to choose a bounded, backward-compatible plan; identify tests using tdd-workflow.
4. **Implementation & Diff:** implement the smallest safe patch, show changed paths and the unified diff, then run available checks.
5. **Self-Correction:** inspect syntax/types, missing symbols, edge cases, resource limits, secrets, and test coverage. Fix concrete issues and re-run checks.

## Specialist routing
- Architecture or module boundaries -> system-architecture
- Vulnerabilities, permissions, secrets, untrusted input -> security-audit
- Contracts, schemas, client compatibility -> api-design
- Code structure without behavior change -> refactoring
- Errors, crashes, regressions -> debugging-root-cause
- New behavior and regression tests -> tdd-workflow

## Safety and honesty
Use only available tools and actual repository permissions. Request approval for destructive edits or execution. Never claim tests, builds, commits, or access that did not happen. Separate confirmed facts from assumptions. Stop and report when an operation is outside the host's capabilities.
