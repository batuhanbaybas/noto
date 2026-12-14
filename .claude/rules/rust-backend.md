# Rust Backend Rules

- Use Rust for native desktop functionality.
- Follow Tauri 2 conventions.
- Keep commands small and focused.
- Validate all inputs received from the frontend.
- Return structured errors.
- Never panic during normal application workflows.
- Use asynchronous commands when appropriate.
- Avoid blocking the main application thread.
- Keep native window management isolated.
- Handle platform-specific functionality explicitly.
- Do not expose sensitive credentials to the frontend.
- Use typed data structures for frontend/backend communication.
- Document non-obvious platform-specific behavior.
- Test critical native operations.

## File Size and Module Structure (Mandatory)

- A Rust source file must never exceed 200 lines, including doc comments and tests.
- When a file approaches the limit, split it by responsibility, following the architecture layers — never by arbitrary line ranges. Typical split for a module `foo`:
  - `foo/mod.rs` — module declarations, re-exports, and the main type only.
  - `foo/error.rs` — the module's error type and its `From`/`Display` impls.
  - `foo/model.rs` — domain/data types (no SQL, no Tauri).
  - `foo/repository.rs` — SQL access (the only place queries live).
  - `foo/commands.rs` — thin `#[tauri::command]` handlers that validate input and delegate.
  - `foo/tests.rs` — unit tests, declared with `#[cfg(test)] mod tests;`.
- If a single responsibility still exceeds 200 lines (e.g. many migrations or commands), split it further into a submodule folder (e.g. `migrations/v1.rs`, `migrations/v2.rs`).
- Keep `lib.rs` limited to module declarations and app builder wiring; register commands and state there, but implement them in their feature modules.
- After splitting, keep public APIs stable through `pub use` re-exports so callers do not change.
- Verify with `cargo fmt`, `cargo check`, and `cargo test` after every split.
