# Frontend Development Rules

## Framework

- Use React and TypeScript.
- Use functional components and hooks.
- Use Tailwind CSS for styling.
- Use shadcn/ui and Radix primitives where appropriate.
- Use Zustand for shared application state.
- Use TanStack Router for routing.

## Atomic Design (Mandatory)

All UI components follow Atomic Design. Atomic Design defines *how components
are composed*; the feature-based folder structure (see `CLAUDE.md`) defines
*who owns them*. Both apply at the same time.

| Level     | What it is                                                                 | Where it lives                                   |
| --------- | -------------------------------------------------------------------------- | ------------------------------------------------ |
| Atoms     | Smallest UI building blocks with no business meaning (Button, Input, Icon, Label, ColorSwatch). shadcn/ui primitives are atoms. | `src/shared/ui/atoms`                            |
| Molecules | Small groups of atoms with one UI purpose (IconButton with tooltip, ColorPicker, SearchField). | `src/shared/ui/molecules`                        |
| Organisms | Larger sections built from molecules/atoms. Feature-agnostic ones are shared; ones bound to feature data/hooks belong to the feature. | `src/shared/ui/organisms` or `src/features/<feature>/components/organisms` |
| Templates | Page-level layouts without real data (e.g. note window frame with title bar + body slot). | `src/shared/ui/templates`                        |
| Pages     | Templates filled with real data. These are the TanStack Router route files. | `src/routes`                                     |

Rules:

- Atoms and molecules are always feature-agnostic and live only in `src/shared/ui`. Features must never define their own atoms or molecules.
- A component may only import components from its own level or lower levels (atoms → nothing; molecules → atoms; organisms → molecules/atoms; templates → organisms/molecules/atoms). Never import upward.
- Atoms and molecules are purely presentational: no TanStack Query, Zustand, Tauri `invoke`, or feature hooks. Data and behavior come in via props.
- Feature organisms connect shared UI to feature hooks; they do not re-implement styling that a shared atom/molecule already provides.
- Configure shadcn/ui (`components.json` aliases) so generated primitives land in `src/shared/ui/atoms`.
- One component per file; the file name matches the component name. Each level exposes its components through an `index.ts`.

## No Duplicate Components (Mandatory)

- Before creating a component, search `src/shared/ui` and the owning feature for an existing one that can be reused or extended.
- Never copy-paste a component or its markup/class lists to make a slightly different version. Extend the existing component with props or variants instead (use `class-variance-authority` variants, as shadcn/ui does).
- If the same UI pattern appears in a second place, extract it immediately into the correct atomic level in `src/shared/ui` and replace both usages.
- If a feature organism becomes needed by another feature, move it to `src/shared/ui/organisms` (making it data-agnostic) instead of importing it across features or duplicating it.
- Shared styling tokens (colors, spacing, radii, note color palette) are defined once in the Tailwind theme, never repeated as hard-coded values in components.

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
