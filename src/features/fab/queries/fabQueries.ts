import { queryOptions } from "@tanstack/react-query";

import { getFabSettings } from "../api/fabApi";

export const fabKeys = {
  all: ["fab"] as const,
  settings: () => [...fabKeys.all, "settings"] as const,
};

export const fabQueries = {
  settings: () =>
    queryOptions({
      queryKey: fabKeys.settings(),
      queryFn: getFabSettings,
      staleTime: Infinity,
    }),
};
