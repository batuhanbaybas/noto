import { useCallback, useEffect, useRef, useState } from "react";

import { useUpdateNoteContent } from "../queries/noteMutations";
import type { Note } from "../schemas/noteSchema";

/** Idle time after the last keystroke before the draft is persisted. */
const SAVE_DEBOUNCE_MS = 500;

/**
 * Local draft of a note with debounced autosave.
 *
 * The visible text is never debounced (it is plain React state); only the
 * write to SQLite is. Saves are fire-and-forget so typing is never blocked, and
 * a failed save keeps the draft and is retried on the next edit or commit.
 */
export function useNoteDraft(note: Note) {
  const [draft, setDraft] = useState(note.content);
  const draftRef = useRef(note.content);
  const savedRef = useRef(note.content);
  const timerRef = useRef<number | undefined>(undefined);
  const { mutateAsync, isError } = useUpdateNoteContent();

  const flush = useCallback(() => {
    window.clearTimeout(timerRef.current);
    const content = draftRef.current;
    if (content === savedRef.current) return;
    mutateAsync({ id: note.id, content }).then(
      () => {
        savedRef.current = content;
      },
      () => {
        // Surfaced through `isError`; the draft stays in memory for a retry.
      },
    );
  }, [mutateAsync, note.id]);

  const update = useCallback(
    (content: string) => {
      draftRef.current = content;
      setDraft(content);
      window.clearTimeout(timerRef.current);
      timerRef.current = window.setTimeout(flush, SAVE_DEBOUNCE_MS);
    },
    [flush],
  );

  // Persist pending changes when the window is hidden or torn down.
  useEffect(() => {
    const onHide = () => flush();
    window.addEventListener("pagehide", onHide);
    document.addEventListener("visibilitychange", onHide);
    return () => {
      window.removeEventListener("pagehide", onHide);
      document.removeEventListener("visibilitychange", onHide);
      flush();
    };
  }, [flush]);

  return { draft, update, flush, saveFailed: isError };
}
