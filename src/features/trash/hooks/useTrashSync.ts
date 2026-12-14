import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { onTrashChanged } from "../api/trashApi";
import { trashKeys } from "../queries/trashQueries";

/**
 * Refreshes the trash lists when a note is deleted or restored elsewhere,
 * for example from a note window while this window is open.
 */
export function useTrashSync(): void {
  const queryClient = useQueryClient();

  useEffect(() => {
    const unlisten = onTrashChanged(() => {
      void queryClient.invalidateQueries({ queryKey: trashKeys.all });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient]);
}
