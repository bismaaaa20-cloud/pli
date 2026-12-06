---
name: refactoring
description: Improve code structure without changing externally observable behavior.
---

# Refactoring

## Workflow
1. Establish current behavior, public contracts, tests, and any known bugs.
2. Identify the smallest structural improvement and why it helps.
3. Add characterization tests for behavior not already covered.
4. Refactor in small reversible steps; keep each diff focused.
5. Compare public APIs, serialized data, configuration, errors, and performance-sensitive paths.
6. Run targeted tests and the full relevant suite; update documentation only where behavior or structure requires it.

## Guardrails
- Do not combine unrelated feature work with a refactor.
- Preserve compatibility unless a breaking change is explicitly approved.
- Avoid speculative abstractions and dependency additions without clear value.
- Preserve formatting and user changes.

## Output
Current design, refactoring goal, affected paths, behavior-preservation evidence, tests run, and remaining risk.
