import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { onFabStateChanged } from "../api/fabApi";
import { fabKeys } from "../queries/fabQueries";

/** Reloads the on/off state when the tray or the snooze timer changes it. */
export function useFabStatusSync() {
  const queryClient = useQueryClient();
  useEffect(() => {
    const unlisten = onFabStateChanged(() => {
      void queryClient.invalidateQueries({ queryKey: fabKeys.status() });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient]);
}
