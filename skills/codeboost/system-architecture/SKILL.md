---
name: system-architecture
description: Map a codebase and design modular, testable systems with explicit boundaries and trade-offs.
---

# System Architecture

Use for new systems, major changes, modular boundaries, scaling, portability, and integration design.

## Workflow
1. Inventory known files, entry points, runtimes, dependencies, deployment assumptions, and external services. Mark unknowns instead of guessing.
2. Draw the component/data-flow map in text or Mermaid. Identify trust boundaries and failure domains.
3. Define module contracts, ownership, error propagation, configuration, resource budgets, and versioning.
4. Compare at least two plausible designs by complexity, performance, security, portability, and maintenance cost.
5. Recommend the smallest architecture that satisfies confirmed requirements.
6. Create a migration sequence with compatibility checkpoints and rollback.

## Review checklist
- Single responsibility and dependency direction.
- No hidden global state or unbounded background work.
- Explicit interfaces, timeouts, cancellation, and resource limits.
- Secrets and untrusted inputs remain inside defined trust boundaries.
- Architecture claims match platform capabilities; a skill is not a tool or server.

## Output
System map, constraints, chosen design, rejected alternatives, module contracts, migration steps, risks, and validation plan.
