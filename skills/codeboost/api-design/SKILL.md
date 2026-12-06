---
name: api-design
description: Design consistent, safe, versionable interfaces for libraries and services.
---

# API Design

## Workflow
1. Identify consumers, runtime/platform constraints, data shapes, error modes, and compatibility requirements.
2. Define resources and operations with clear naming, types, preconditions, postconditions, and side effects.
3. Make errors explicit and stable; distinguish invalid input, unavailable capability, permission denial, timeout, and internal failure.
4. Add validation, pagination/limits, idempotency, cancellation, and versioning where appropriate.
5. Keep secrets out of URLs, logs, examples, and client-side configuration.
6. Provide examples, contract tests, and migration notes for breaking changes.

## Review checklist
- Are defaults safe and bounded?
- Are optional fields and null semantics unambiguous?
- Can clients retry safely?
- Are destructive operations explicit?
- Are permissions enforced server-side?
- Are error messages useful without leaking sensitive details?

## Output
Contract, request/response examples, errors, security/limits, compatibility policy, and contract-test plan.
