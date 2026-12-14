import { useCallback, useEffect, useRef, useState } from "react";

import {
  hideFab,
  onFabBlur,
  runQuickAction,
  setFabExpanded,
} from "../api/fabApi";
import { FOLD_MS } from "../lib/fabLayout";
import type { Direction, QuickAction } from "../schemas/fabSchema";

const DEFAULT_DIRECTION: Direction = { dx: 1, dy: 1 };

/**
 * State of the floating button. `expanded` means the window has grown to make
 * room for the fan; `open` means the fan is showing. They differ briefly so
 * the fan can animate in after the window grew and out before it shrinks.
 */
export function useFab() {
  const [expanded, setExpanded] = useState(false);
  const [open, setOpen] = useState(false);
  const [direction, setDirection] = useState<Direction>(DEFAULT_DIRECTION);
  const [failed, setFailed] = useState(false);
  const busy = useRef(false);
  const state = useRef({ expanded, open });
  state.current = { expanded, open };

  const expand = useCallback(async () => {
    if (busy.current) return;
    busy.current = true;
    try {
      setDirection(await setFabExpanded(true));
      setExpanded(true);
      // Next frame, so the items start folded and visibly spread out.
      requestAnimationFrame(() => setOpen(true));
      setFailed(false);
    } catch {
      setFailed(true);
    } finally {
      busy.current = false;
    }
  }, []);

  const collapse = useCallback(async () => {
    if (busy.current || !state.current.expanded) return;
    busy.current = true;
    setOpen(false);
    await new Promise((resolve) => setTimeout(resolve, FOLD_MS));
    try {
      await setFabExpanded(false);
      setExpanded(false);
    } catch {
      setFailed(true);
    } finally {
      busy.current = false;
    }
  }, []);

  const toggle = useCallback(() => {
    void (state.current.expanded ? collapse() : expand());
  }, [collapse, expand]);

  const run = useCallback(
    async (action: QuickAction) => {
      try {
        await runQuickAction(action);
        setFailed(false);
      } catch {
        setFailed(true);
      }
      await collapse();
    },
    [collapse],
  );

  /** Folds the fan, then hides the button for a while. */
  const hide = useCallback(async () => {
    await collapse();
    try {
      await hideFab();
    } catch {
      setFailed(true);
    }
  }, [collapse]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") void collapse();
    };
    window.addEventListener("keydown", onKey);
    const unlisten = onFabBlur(() => void collapse());
    return () => {
      window.removeEventListener("keydown", onKey);
      void unlisten.then((stop) => stop());
    };
  }, [collapse]);

  return { expanded, open, direction, failed, toggle, run, hide };
}
