import { useEffect } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";

import { onNoteWindowsChanged } from "../api/notesApi";
import { useSetAlwaysOnTop } from "../queries/noteMutations";
import { noteKeys, noteQueries } from "../queries/noteQueries";

/**
 * Pin state of a note window. It also follows changes made elsewhere, for
 * example the tray's "Always on Top" item.
 */
export function useAlwaysOnTop(noteId: string) {
  const queryClient = useQueryClient();
  const { data: pinned = false } = useQuery(noteQueries.alwaysOnTop(noteId));
  const { mutate } = useSetAlwaysOnTop(noteId);

  useEffect(() => {
    const unlisten = onNoteWindowsChanged(() => {
      void queryClient.invalidateQueries({
        queryKey: noteKeys.alwaysOnTop(noteId),
      });
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient, noteId]);

  return { pinned, toggle: () => mutate(!pinned) };
}
