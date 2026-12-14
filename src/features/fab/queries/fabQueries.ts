import { queryOptions } from "@tanstack/react-query";

import { getFabSettings, getFabStatus } from "../api/fabApi";

export const fabKeys = {
  all: ["fab"] as const,
  settings: () => [...fabKeys.all, "settings"] as const,
  status: () => [...fabKeys.all, "status"] as const,
};

export const fabQueries = {
  settings: () =>
    queryOptions({
      queryKey: fabKeys.settings(),
      queryFn: getFabSettings,
      staleTime: Infinity,
    }),
  status: () =>
    queryOptions({
      queryKey: fabKeys.status(),
      queryFn: getFabStatus,
      staleTime: Infinity,
    }),
};
