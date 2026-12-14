import { useCallback, useEffect, useState } from "react";

import { onNoteReveal } from "../api/notesApi";

/**
 * True for a moment when this note window should highlight itself: when it
 * opens, and whenever the app asks for it (e.g. "Show" in All Notes).
 */
export function useReveal(): { revealing: boolean; onRevealEnd: () => void } {
  const [revealing, setRevealing] = useState(true);

  useEffect(() => {
    const unlisten = onNoteReveal(() => setRevealing(true));
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

  const onRevealEnd = useCallback(() => setRevealing(false), []);
  return { revealing, onRevealEnd };
}
