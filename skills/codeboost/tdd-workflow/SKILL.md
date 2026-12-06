---
name: tdd-workflow
description: Implement features through small failing tests, minimal code, and verified refactoring.
---

# TDD Workflow

## Cycle
1. Convert the requirement into an observable behavior and edge cases.
2. Write the smallest test that demonstrates the missing behavior.
3. Run it and confirm it fails for the expected reason.
4. Implement the minimum production change.
5. Re-run the focused test, then related tests.
6. Refactor only while the suite remains green.
7. Add negative, boundary, regression, and resource-limit tests.

## Test quality
- Prefer deterministic tests and injected clocks/filesystems where practical.
- Avoid network dependencies and real credentials.
- Test permission denial, malformed inputs, timeouts, ambiguous patch matches, rollback, and cleanup.
- A test that was written but not executed is not a passing test.

## Output
Behavior, failing test evidence, implementation, passing results, coverage gaps, and next tests.
