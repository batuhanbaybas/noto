import { createFileRoute } from "@tanstack/react-router";
import { z } from "zod";

import { NoteListWindow, noteQueries } from "@/features/notes";

const searchSchema = z.object({ q: z.string().catch("") });

export const Route = createFileRoute("/_app/notes/")({
  validateSearch: searchSchema,
  loaderDeps: ({ search }) => ({ q: search.q }),
  loader: ({ context, deps }) =>
    context.queryClient.ensureQueryData(noteQueries.list(deps.q)),
  component: NoteListRoute,
});

function NoteListRoute() {
  const { q } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <NoteListWindow
      query={q}
      onQueryChange={(next) =>
        void navigate({ search: { q: next }, replace: true })
      }
    />
  );
}
