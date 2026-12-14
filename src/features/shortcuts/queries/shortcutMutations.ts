import { useMutation, useQueryClient } from "@tanstack/react-query";

import { resetShortcut, setShortcut } from "../api/shortcutsApi";
import type { Binding } from "../schemas/bindingSchema";
import { shortcutKeys } from "./shortcutQueries";

/** Both commands answer with the updated list, so no refetch is needed. */
function useBindingsMutation<TVariables>(
  run: (variables: TVariables) => Promise<Binding[]>,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (bindings) =>
      queryClient.setQueryData(shortcutKeys.list(), bindings),
  });
}

interface SetShortcutVariables {
  action: string;
  accelerator: string | null;
}

export const useSetShortcut = () =>
  useBindingsMutation(({ action, accelerator }: SetShortcutVariables) =>
    setShortcut(action, accelerator),
  );

export const useResetShortcut = () => useBindingsMutation(resetShortcut);
