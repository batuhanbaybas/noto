import { queryOptions } from "@tanstack/react-query";

import { listShortcuts } from "../api/shortcutsApi";

export const shortcutKeys = {
  all: ["shortcuts"] as const,
  list: () => [...shortcutKeys.all, "list"] as const,
};

export const shortcutQueries = {
  list: () =>
    queryOptions({
      queryKey: shortcutKeys.list(),
      queryFn: listShortcuts,
      staleTime: Infinity,
    }),
};
