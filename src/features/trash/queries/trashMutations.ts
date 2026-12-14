import { useMutation, useQueryClient } from "@tanstack/react-query";

import { emptyTrash, purgeNote, restoreNote } from "../api/trashApi";
import { trashKeys } from "./trashQueries";

/** Builds a mutation that refreshes every trash list when it succeeds. */
function useTrashMutation<TVariables>(
  run: (variables: TVariables) => Promise<void>,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: trashKeys.all }),
  });
}

export const useRestoreNote = () => useTrashMutation(restoreNote);
export const usePurgeNote = () => useTrashMutation(purgeNote);
export const useEmptyTrash = () => useTrashMutation<void>(() => emptyTrash());
