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
