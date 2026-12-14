import { createFileRoute } from "@tanstack/react-router";

import { fabQueries } from "@/features/fab";
import { SettingsWindow } from "@/features/settings";

export const Route = createFileRoute("/_app/settings")({
  loader: ({ context }) =>
    Promise.all([
      context.queryClient.ensureQueryData(fabQueries.settings()),
      context.queryClient.ensureQueryData(fabQueries.status()),
    ]),
  component: SettingsWindow,
});
