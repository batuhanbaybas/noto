# Frontend Development Rules

## Framework

- Use React and TypeScript.
- Use functional components and hooks.
- Use Tailwind CSS for styling.
- Use shadcn/ui and Radix primitives where appropriate.
- Use Zustand for shared application state.
- Use TanStack Router for routing.

## Component Design

- Keep components small and focused.
- Separate business logic from presentation.
- Avoid unnecessary prop drilling.
- Prefer composition over complex conditional components.
- Reuse existing UI primitives.
- Keep note editor components lightweight.

## State Management

- Use local component state for temporary UI interactions.
- Use Zustand for shared client-side state.
- Do not duplicate database state unnecessarily.
- Treat SQLite-backed data as persistent application data.
- Handle asynchronous operations explicitly.

## Desktop UI

- Design for independent floating windows.
- Support different window sizes.
- Ensure editor usability at small dimensions.
- Avoid unnecessary navigation and visual clutter.
- Support keyboard accessibility.
- Do not assume a browser-only environment.

## Performance

- Avoid unnecessary re-renders while typing.
- Debounce persistence operations.
- Do not debounce the visible editor state.
- Use memoization only when it provides measurable benefits.
