import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { onFabSettingsChanged } from "../api/fabApi";
import { fabKeys } from "../queries/fabQueries";

/** Reloads the settings when another window (Settings) changes them. */
export function useFabSettingsSync() {
  const queryClient = useQueryClient();
  useEffect(() => {
    const unlisten = onFabSettingsChanged(() => {
      void queryClient.invalidateQueries({ queryKey: fabKeys.settings() });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient]);
}
