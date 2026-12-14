import { createFileRoute } from "@tanstack/react-router";
import { z } from "zod";

import { TrashWindow, trashQueries } from "@/features/trash";

const searchSchema = z.object({ q: z.string().catch("") });

export const Route = createFileRoute("/_app/trash")({
  validateSearch: searchSchema,
  loaderDeps: ({ search }) => ({ q: search.q }),
  loader: ({ context, deps }) =>
    context.queryClient.ensureQueryData(trashQueries.list(deps.q)),
  component: TrashRoute,
});

function TrashRoute() {
  const { q } = Route.useSearch();
  const navigate = Route.useNavigate();

  return (
    <TrashWindow
      query={q}
      onQueryChange={(next) =>
        void navigate({ search: { q: next }, replace: true })
      }
    />
  );
}
