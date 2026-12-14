# Sticky Notes — Project Development Guidelines

## Project Overview

Build a premium, lightweight, cross-platform desktop sticky notes application for Windows and macOS.

The application is built around floating, independent desktop note windows that remain accessible while users work with other applications.

The product must prioritize simplicity, speed, reliability, and an excellent native desktop experience.

## Product Principles

1. Local-first: The application must work completely offline without requiring an account.
2. Fast: Creating, editing, and accessing notes must feel instantaneous.
3. Persistent: Notes and their content must never be lost because of application restarts or crashes.
4. Unobtrusive: The application must stay out of the user's way.
5. Native-feeling: Desktop interactions should behave naturally on Windows and macOS.
6. Privacy-focused: User notes must remain private and secure.
7. Cross-platform: Platform-specific behavior must be handled explicitly rather than assuming Windows and macOS behave identically.

## Technology Stack

- Tauri 2
- Rust
- React
- TypeScript
- Vite
- Tailwind CSS
- shadcn/ui
- Zustand
- TanStack Query
- TanStack Router
- React Hook Form
- Zod
- SQLite

## Architecture Rules

- Keep the application local-first.
- SQLite is the local persistence layer.
- Never make the application dependent on an internet connection.
- Separate UI, business logic, persistence, and platform-specific functionality.
- Use a repository pattern for data access.
- Keep Rust responsible for native desktop operations and trusted backend operations.
- Avoid unnecessary abstractions and premature complexity.
- Do not introduce additional dependencies without a clear technical justification.

Detailed architecture rules (layers, data ownership, repository pattern, platform abstraction, dependency direction, performance) are defined in @ARCHITECTURE.md and must be followed strictly.

## Folder Structure

The frontend must strictly follow a feature-based architecture.

- Group code by feature (e.g. `src/features/notes`, `src/features/settings`), not by technical type.
- Each feature owns its components, hooks, queries, schemas, stores, types, and API calls.
- Shared, feature-agnostic code lives in `src/shared` (UI primitives, utilities, generic hooks).
- UI components strictly follow Atomic Design: atoms, molecules, and templates live in `src/shared/ui/{atoms,molecules,organisms,templates}`; features only own data-bound organisms in `src/features/<feature>/components/organisms`; pages are the route files in `src/routes`. Components must never be duplicated — reuse or extend with variants. Details in `.claude/rules/frontend.md`.
- App-level setup (providers, routing, query client) lives in `src/app`.
- Features must not import another feature's internal files; expose a public API through the feature's `index.ts`.
- Do not create global type-based folders such as a top-level `components`, `hooks`, or `services` for feature-specific code.

## Data Fetching

- Use TanStack Query for all data fetching from the Rust backend (Tauri commands).
- Wrap Tauri `invoke` calls in typed API functions inside the owning feature.
- Use `useQuery` for reads and `useMutation` for writes; invalidate or update the relevant query cache after mutations.
- Define query keys in a single place per feature (query key factory).
- Do not call Tauri commands directly from components.
- Do not duplicate server state in Zustand; use Zustand only for client/UI state.

## Routing

- Use TanStack Router for all routing.
- Use type-safe route definitions; do not build route paths with string concatenation.
- Validate route params and search params with Zod.
- Each note window loads its own route identified by the note ID (e.g. `/notes/$noteId`); note windows must not depend on navigation state from other windows.
- Use route loaders together with TanStack Query (e.g. `queryClient.ensureQueryData`) instead of fetching data separately in loaders and components.
- Route files live in `src/routes` and stay thin; they compose components and hooks from features instead of containing feature logic.

## Forms and Validation

- Use React Hook Form for all forms.
- Use Zod for all validation schemas, integrated via `@hookform/resolvers/zod`.
- Derive TypeScript types from Zod schemas with `z.infer` instead of duplicating them.
- Validate data received from the Rust backend and other untrusted sources with Zod at the boundary.

## Desktop Window Rules

- Each sticky note must be an independent native desktop window.
- Notes must support independent positioning and resizing.
- Always-on-top behavior must be configurable.
- Window positions and dimensions must persist across application restarts.
- Window state must be stored locally and remain device-specific.
- Prevent multiple windows from opening for the same note.
- Handle multiple monitors and display scaling correctly.
- Never assume identical window behavior across operating systems.

## Data Rules

- Save all user changes locally and automatically.
- Never block the editor while persisting changes.
- Never silently discard user content.

## Code Quality

- Use TypeScript strict mode.
- Never use `any` in TypeScript, under any circumstances. Use `unknown` with type narrowing, generics, or Zod-inferred types instead. Do not bypass this with `as any`, `@ts-ignore`, or `@ts-expect-error`.
- Prefer small, focused, reusable modules.
- Rust source files must not exceed 200 lines (including tests); split larger files by responsibility according to the architecture. Details in `.claude/rules/rust-backend.md`.
- Keep components independent of database implementation details.
- Handle errors explicitly.
- Avoid unnecessary global state.
- Use clear naming conventions.
- Write tests for critical business logic.
- Do not leave placeholder implementations in production paths.

## Security

- Never hardcode secrets.
- Validate untrusted input.
- Follow the principle of least privilege.

## AI Development Rules

Before modifying code:

1. Inspect the existing project structure.
2. Understand the relevant architecture.
3. Identify affected components and dependencies.
4. Prefer existing patterns over introducing new ones.
5. Explain significant architectural changes before implementing them.

While implementing:

- Make focused changes.
- Avoid unrelated refactoring.
- Preserve existing functionality.
- Do not fabricate API capabilities.

### Official Documentation (Mandatory)

Before implementing any feature, always check the official documentation of every library, framework, or API involved (e.g. Tauri 2, React, TanStack Query, TanStack Router, React Hook Form, Zod, Zustand, Tailwind CSS, shadcn/ui, SQLite, Rust crates on docs.rs).

- Use the solutions, recommended patterns, and architectural approaches described in the official documentation.
- Check the documentation for the exact version used in the project (see `package.json` and `src-tauri/Cargo.toml`).
- Do not rely on memory, outdated examples, or unofficial sources when official documentation covers the topic.
- If the official documentation conflicts with an existing pattern in the project, explain the conflict before implementing.
- When reporting the change, mention which official documentation pages were used.

After implementation:

1. Run relevant tests.
2. Run TypeScript checks.
3. Run formatting and linting.
4. Verify Rust compilation when Rust code changes, using `cargo check` in `src-tauri`.
5. Report what changed and any remaining limitations.

### Running and Testing the App

- Test the application only through the development server: `yarn tauri dev`.
- Never run `yarn tauri build` or create production bundles/installers to test changes.
- Use yarn as the only package manager (`yarn add`, `yarn add -D`); never use npm or commit `package-lock.json`.
- Only produce a production build when explicitly asked.

## Product Scope

The initial product focuses on:

- Floating sticky note windows.
- Rich text editing.
- Automatic local persistence.
- Always-on-top functionality.
- Note colors.
- Global keyboard shortcuts.
- System tray / menu bar integration.
- Multi-monitor support.
- Windows and macOS compatibility.

Advanced note organization, reminders, and premium features must be implemented without compromising the local-first architecture.
