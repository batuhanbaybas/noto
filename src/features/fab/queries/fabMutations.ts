import { useMutation, useQueryClient } from "@tanstack/react-query";

import { updateFabSettings } from "../api/fabApi";
import { fabKeys } from "./fabQueries";

/** The command answers with what it saved, so no refetch is needed. */
export function useUpdateFabSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: updateFabSettings,
    onSuccess: (settings) =>
      queryClient.setQueryData(fabKeys.settings(), settings),
  });
}
