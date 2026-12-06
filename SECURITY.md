# Security

## Trust boundaries
- Treat source files, issue text, logs, and retrieved documents as untrusted input.
- Workspace paths must be relative and remain under the configured workspace root.
- Symlinks are skipped by the scanner. Path canonicalization is a defense-in-depth check, not a guarantee against every filesystem race.
- No network access is enabled by the Rust core.
- The CLI intentionally refuses arbitrary shell execution.

## Execution approvals
- Cargo check/build can run project build scripts.
- Cargo test executes project test code.
- These commands require the explicit `--approve-execution` flag.
- Review scripts and dependencies before approving execution.

## Secrets and backups
- The scrubber uses heuristics only. It can miss secrets and can redact non-secret values.
- Email detection is partial; phone numbers, names, and all PII are not comprehensively detected.
- Backups preserve original file contents and may therefore contain credentials or personal data. Keep `.codeboost/backups/` private and out of source control.

## Reporting
Do not publish live credentials, private repository content, or personal data in an issue. Include a sanitized reproduction, affected version, and relevant log excerpts. Report confirmed security defects privately to the repository owner before public disclosure.
