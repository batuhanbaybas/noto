# Project Rules

- This is a cross-platform desktop application built with Tauri 2.
- Supported operating systems: Windows and macOS.
- React and TypeScript are used for the frontend.
- Rust is used for native desktop functionality.
- SQLite provides local persistence.
- The application must follow a local-first architecture.
- Every note must be an independent desktop window.
- Never introduce server dependencies for core local functionality.
- Follow the established architecture and naming conventions.
- Prefer maintainable, straightforward solutions over unnecessary abstractions.
- Always consider cross-platform compatibility.
- Never silently discard user data.
- Run relevant tests and type checks after making changes.
