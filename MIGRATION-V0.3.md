# v0.3.0 to v0.4.0 migration status

## Preserved surface
The v0.4.0 CLI retains these command names from the earlier documented interface:

- `init`
- `scan`
- `context`
- `check`
- `run`
- `test`
- `build`
- `rollback`
- `bridge`

The previous guide names `unit-testing`, `documentation`, and `database-migrations` remain under `skills/legacy/`. New specialist workflows are added under `skills/codeboost/`.

## Important compatibility gap
The v0.3.0 archive was identified in the project Library, but this branch has not yet received a verified file-by-file source merge from that archive. Keeping command names and guide names is not proof that the old command semantics or all internal Python modules are preserved.

Before treating v0.4.0 as a drop-in upgrade:
1. Extract and inventory the original v0.3.0 archive.
2. Compare every old module and public function against the v0.4.0 core/CLI.
3. Add behavior-parity tests for each command.
4. Confirm config formats, provider adapters, bridge protocol, patch behavior, and rollback behavior.
5. Publish a migration table with each feature marked preserved, replaced, or intentionally removed.

Do not delete or overwrite the original v0.3.0 archive while this audit is incomplete.
