import { createFileRoute } from "@tanstack/react-router";

import { FabTip, fabQueries } from "@/features/fab";

export const Route = createFileRoute("/fab-tip")({
  loader: ({ context }) =>
    context.queryClient.ensureQueryData(fabQueries.settings()),
  component: FabTip,
});
