import { createFileRoute } from "@tanstack/react-router";

import { ShortcutsWindow, shortcutQueries } from "@/features/shortcuts";

export const Route = createFileRoute("/shortcuts")({
  loader: ({ context }) =>
    context.queryClient.ensureQueryData(shortcutQueries.list()),
  component: ShortcutsWindow,
});
