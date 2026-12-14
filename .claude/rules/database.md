# Database Rules

## SQLite

- SQLite is the primary local persistence layer.
- All note changes must be persisted to SQLite.
- Use database transactions for multi-step operations.
- Use migrations for schema changes.
- Keep database access inside repository modules.
- Use indexes for frequently queried fields.
