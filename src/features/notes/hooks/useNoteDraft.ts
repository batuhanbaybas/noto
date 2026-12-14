import { useCallback, useEffect, useRef, useState } from "react";

import { useUpdateNoteContent } from "../queries/noteMutations";
import type { Note } from "../schemas/noteSchema";

/** Idle time after the last keystroke before the draft is persisted. */
const SAVE_DEBOUNCE_MS = 500;

/**
 * Debounced autosave for a note being edited.
 *
 * The editor owns the visible text and is never debounced; only the write to
 * SQLite is. Saves are fire-and-forget so typing is never blocked, and
 * a failed save keeps the draft and is retried on the next edit or commit.
 */
export function useNoteDraft(note: Note) {
  const draftRef = useRef(note.content);
  const savedRef = useRef(note.content);
  // Only flips when the note goes from empty to not empty (or back), so it
  // does not re-render the window on every keystroke.
  const [isEmpty, setIsEmpty] = useState(note.content.trim() === "");
  const timerRef = useRef<number | undefined>(undefined);
  const { mutateAsync, isError } = useUpdateNoteContent();

  /** Saves pending changes now. Resolves to false if the save failed. */
  const flush = useCallback(async (): Promise<boolean> => {
    window.clearTimeout(timerRef.current);
    const content = draftRef.current;
    if (content === savedRef.current) return true;
    try {
      await mutateAsync({ id: note.id, content });
      savedRef.current = content;
      return true;
    } catch {
      // Surfaced through `isError`; the draft stays in memory for a retry.
      return false;
    }
  }, [mutateAsync, note.id]);

  const update = useCallback(
    (content: string) => {
      draftRef.current = content;
      setIsEmpty(content.trim() === "");
      window.clearTimeout(timerRef.current);
      timerRef.current = window.setTimeout(
        () => void flush(),
        SAVE_DEBOUNCE_MS,
      );
    },
    [flush],
  );

  // Persist pending changes when the window is hidden or torn down.
  useEffect(() => {
    const onHide = () => void flush();
    window.addEventListener("pagehide", onHide);
    document.addEventListener("visibilitychange", onHide);
    return () => {
      window.removeEventListener("pagehide", onHide);
      document.removeEventListener("visibilitychange", onHide);
      void flush();
    };
  }, [flush]);

  /** `isEmpty` is true when the note has no text, including unsaved edits. */
  return { update, flush, isEmpty, saveFailed: isError };
}
