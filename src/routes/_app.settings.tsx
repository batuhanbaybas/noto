import { createFileRoute } from "@tanstack/react-router";

import { fabQueries } from "@/features/fab";
import { SettingsWindow } from "@/features/settings";

export const Route = createFileRoute("/_app/settings")({
  loader: ({ context }) =>
    context.queryClient.ensureQueryData(fabQueries.settings()),
  component: SettingsWindow,
});
