import { queryOptions } from "@tanstack/react-query";

import { getAppVersion } from "../api/appApi";

export const appKeys = {
  all: ["app"] as const,
  version: () => [...appKeys.all, "version"] as const,
};

export const appQueries = {
  version: () =>
    queryOptions({
      queryKey: appKeys.version(),
      queryFn: getAppVersion,
      staleTime: Infinity,
    }),
};
