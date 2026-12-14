---
name: local-first
description: Design, implement, debug, and test reliable local-first persistence with SQLite. Use when implementing note saving, offline behavior, data durability, or local data consistency.
---

# Local-First Persistence

## Objective

Implement reliable local persistence with SQLite.

The application must remain fully functional without an internet connection.

## Core Principles

1. SQLite is the single source of truth for note data.
2. Save every user change locally.
3. Never block user interactions while persisting.
4. Never depend on network connectivity for any functionality.
5. Never assume write operations complete successfully; handle failures explicitly.
6. Never silently discard user content.

## Required Components

- Local repository (SQLite)
- Persistence service for debounced note saves
- Save status manager (e.g. saving, saved, failed)

## Save Workflow

1. Update the visible editor state immediately.
2. Debounce persistence of high-frequency edits.
3. Validate data before writing.
4. Write changes using SQLite transactions when multiple steps are involved.
5. Update the save status.
6. On failure, keep the unsaved content in memory, surface the error, and retry.
7. Flush pending saves before a note window closes or the application exits.

## Performance

- Coalesce repeated pending edits into a single write.
- Avoid writing unchanged records.
- Keep editor updates independent from persistence operations.

## Testing

Test:

- Note creation.
- Note editing.
- Note deletion.
- Application restart after edits.
- Closing a note window with pending changes.
- Failed write operations.
- Rapid consecutive edits.

## Implementation Checklist

Before completing a persistence task, verify:

- The application works fully offline.
- Changes survive application restarts.
- Pending changes are flushed before window close and application exit.
- Write failures do not break the editor or lose content.
