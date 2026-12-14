import { createFileRoute } from "@tanstack/react-router";

import { FloatingActionButton, fabQueries } from "@/features/fab";

export const Route = createFileRoute("/fab")({
  loader: ({ context }) =>
    context.queryClient.ensureQueryData(fabQueries.settings()),
  component: FloatingActionButton,
});
