import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { onNoteWindowsChanged } from "../api/notesApi";

/**
 * Refreshes the note lists when a note window opens, closes, or is shown or
 * hidden (for example from the tray or a shortcut while this list is open).
 */
export function useNoteListSync(): void {
  const queryClient = useQueryClient();

  useEffect(() => {
    const unlisten = onNoteWindowsChanged(() => {
      void queryClient.invalidateQueries({ queryKey: ["note-list"] });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient]);
}
