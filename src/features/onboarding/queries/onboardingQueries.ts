import { queryOptions } from "@tanstack/react-query";

import { getPlatform } from "../api/onboardingApi";

export const onboardingKeys = {
  all: ["onboarding"] as const,
  platform: () => [...onboardingKeys.all, "platform"] as const,
};

export const onboardingQueries = {
  platform: () =>
    queryOptions({
      queryKey: onboardingKeys.platform(),
      queryFn: getPlatform,
      staleTime: Infinity,
    }),
};
