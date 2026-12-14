# Architecture Rules

## Architectural Boundaries

The application must maintain clear separation between the following layers:

1. Presentation Layer
   - React components
   - Pages and routes
   - UI state
   - User interactions

2. Application Layer
   - Use cases
   - Business workflows
   - Note management

3. Domain Layer
   - Note entities
   - Note business rules
   - Domain validation

4. Infrastructure Layer
   - SQLite repositories
   - Native Tauri integrations
   - System APIs

These layers live inside each feature folder (see Folder Structure in `CLAUDE.md`); they are not top-level folders.

## Data Ownership

SQLite is the single source of truth for note data.

## Repository Pattern

All database operations must be accessed through repository interfaces.

Do not execute SQL queries directly inside React components.

## Platform Abstraction

Platform-specific behavior must be isolated behind service interfaces.

Examples:

- Window management
- Global shortcuts
- System tray
- Application startup
- Monitor detection

Avoid spreading operating-system checks throughout the application.

## Dependency Direction

Presentation → Application → Domain

Infrastructure implements interfaces defined by the application or domain layers.

The domain layer must not depend on React, Tauri, or SQLite.

## Performance

- Avoid unnecessary React re-renders.
- Keep note windows lightweight.
- Avoid loading the entire note collection into every window.
- Use efficient SQLite queries.
- Debounce high-frequency editor updates.
- Avoid unnecessary background polling.
