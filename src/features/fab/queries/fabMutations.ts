import { useMutation, useQueryClient } from "@tanstack/react-query";

import { revealFab, setFabEnabled, updateFabSettings } from "../api/fabApi";
import type { FabSettings } from "../schemas/fabSchema";
import { fabKeys } from "./fabQueries";

/**
 * Shows the new settings right away (so a dropped item does not jump back
 * while saving), then keeps what the command answered. A failure restores the
 * previous settings.
 */
export function useUpdateFabSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: updateFabSettings,
    onMutate: async (next) => {
      await queryClient.cancelQueries({ queryKey: fabKeys.settings() });
      const previous = queryClient.getQueryData<FabSettings>(
        fabKeys.settings(),
      );
      queryClient.setQueryData(fabKeys.settings(), next);
      return { previous };
    },
    onError: (_error, _next, context) => {
      if (context?.previous) {
        queryClient.setQueryData(fabKeys.settings(), context.previous);
      }
    },
    onSuccess: (settings) =>
      queryClient.setQueryData(fabKeys.settings(), settings),
  });
}

/** Turns the floating button on or off. */
export function useSetFabEnabled() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: setFabEnabled,
    onSuccess: (status) => queryClient.setQueryData(fabKeys.status(), status),
  });
}

/** Shows a tucked-away button again right now. */
export function useRevealFab() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: revealFab,
    onSuccess: (status) => queryClient.setQueryData(fabKeys.status(), status),
  });
}
