import { useRef, type PointerEvent } from "react";

const DRAG_THRESHOLD_PX = 4;

interface Handlers {
  onPointerDown: (event: PointerEvent) => void;
  onPointerMove: (event: PointerEvent) => void;
  /** Wrap the click handler: it is skipped when the press turned into a drag. */
  guardClick: (handler: () => void) => () => void;
}

/**
 * Tells a click from a drag on one element. Moving the pointer more than a few
 * pixels while pressed starts `startDrag`; a plain press is a click.
 */
export function useDragOrClick(
  startDrag: () => void,
  enabled: boolean,
): Handlers {
  const origin = useRef<{ x: number; y: number } | null>(null);
  const dragged = useRef(false);

  return {
    onPointerDown: (event) => {
      origin.current = { x: event.clientX, y: event.clientY };
      dragged.current = false;
    },
    onPointerMove: (event) => {
      const start = origin.current;
      if (!enabled || !start || dragged.current) return;
      const moved = Math.hypot(
        event.clientX - start.x,
        event.clientY - start.y,
      );
      if (moved < DRAG_THRESHOLD_PX) return;
      dragged.current = true;
      origin.current = null;
      startDrag();
    },
    guardClick: (handler) => () => {
      if (!dragged.current) handler();
      dragged.current = false;
    },
  };
}
