import { createFileRoute } from "@tanstack/react-router";

import { FloatingActionButton } from "@/features/fab";

export const Route = createFileRoute("/fab")({
  component: FloatingActionButton,
});
