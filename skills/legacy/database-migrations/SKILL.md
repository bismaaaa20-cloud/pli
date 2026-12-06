---
name: database-migrations
description: Legacy v0.3.0 database migration guide retained for migration compatibility.
---

# Legacy Database Migrations Guide

This guide name is retained from v0.3.0.

- Review schema, data volume, constraints, indexes, and rollback needs before editing.
- Prefer small, versioned, repeatable migrations.
- Make destructive data changes explicit and require approval.
- Test migrations against representative data and verify both upgrade and rollback paths.
- Never assume a rollback is safe after writes have occurred; document irreversible operations.
