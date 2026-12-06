---
name: debugging-root-cause
description: Diagnose defects from reproducible evidence, isolate root causes, and verify minimal fixes.
---

# Debugging Root Cause

## Workflow
1. Capture exact error text, stack trace, affected version/branch, environment, recent changes, and reproduction steps.
2. Reduce to the smallest reproducible case without deleting evidence.
3. Trace the failing value/control path from the first incorrect state, not just the final exception.
4. Separate root cause from symptoms and list competing hypotheses with evidence.
5. Add a regression test before or alongside the minimal fix.
6. Re-run targeted tests, relevant suite, and static checks; compare behavior before/after.

## Guardrails
- Do not invent logs, line numbers, or test results.
- Do not make unrelated refactors during a bug fix.
- Inspect asynchronous races, stale state, invalid inputs, resource exhaustion, and platform-specific paths.
- Preserve user changes; snapshot before risky edits.

## Output
Reproduction, evidence, root cause, minimal patch, regression test, validation results, and residual risks.
