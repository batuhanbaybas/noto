import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
} from "react";

interface Drag<T extends string> {
  id: T;
  startIndex: number;
  startY: number;
  /** Height of one row, used as the distance between slots. */
  step: number;
  offset: number;
  target: number;
}

interface ReorderDrag<T extends string> {
  /** Items in the order to show (the new order is kept until it is saved). */
  order: readonly T[];
  draggingId: T | null;
  /** Attach to each row so it can be measured. */
  rowRef: (id: T) => (element: HTMLElement | null) => void;
  /** Moves the row with the pointer and slides the others out of the way. */
  rowStyle: (id: T) => CSSProperties | undefined;
  /** Attach to a row's drag handle. */
  handleProps: (id: T) => { onPointerDown: (event: PointerEvent) => void };
}

/** How long a dropped order is held while it is being saved. */
const HOLD_MS = 1000;

function reordered<T>(list: readonly T[], from: number, to: number): T[] {
  const next = [...list];
  const [item] = next.splice(from, 1);
  next.splice(to, 0, item);
  return next;
}

/**
 * Drag-to-reorder for a vertical list, using pointer events (no dependency).
 * The grabbed row follows the pointer and the rows it passes slide aside, so
 * it is always clear what is held and where it will land. Native HTML5 drag
 * and drop is avoided because the webview intercepts it.
 * `onCommit` receives the new order once, when the pointer is released.
 */
export function useReorderDrag<T extends string>(
  items: readonly T[],
  onCommit: (order: T[]) => void,
): ReorderDrag<T> {
  const [drag, setDrag] = useState<Drag<T> | null>(null);
  const [held, setHeld] = useState<T[] | null>(null);
  const rows = useRef(new Map<T, HTMLElement>());
  const latest = useRef<Drag<T> | null>(null);
  const commit = useRef(onCommit);
  commit.current = onCommit;
  const itemsKey = items.join();
  const draggingId = drag?.id ?? null;

  // The saved order arrived: stop holding the dropped one.
  useEffect(() => setHeld(null), [itemsKey]);
  // If saving failed the order never changes; do not hold it forever.
  useEffect(() => {
    if (!held) return;
    const timer = setTimeout(() => setHeld(null), HOLD_MS);
    return () => clearTimeout(timer);
  }, [held]);

  useEffect(() => {
    if (draggingId === null) return;
    const lastIndex = items.length - 1;

    const onMove = (event: globalThis.PointerEvent) => {
      const current = latest.current;
      if (!current) return;
      const min = -current.startIndex * current.step;
      const max = (lastIndex - current.startIndex) * current.step;
      const offset = Math.min(
        max,
        Math.max(min, event.clientY - current.startY),
      );
      const target = Math.min(
        lastIndex,
        Math.max(0, Math.round(current.startIndex + offset / current.step)),
      );
      latest.current = { ...current, offset, target };
      setDrag(latest.current);
    };

    const finish = (apply: boolean) => {
      const current = latest.current;
      latest.current = null;
      setDrag(null);
      if (apply && current && current.target !== current.startIndex) {
        const next = reordered(items, current.startIndex, current.target);
        setHeld(next);
        commit.current(next);
      }
    };
    const onUp = () => finish(true);
    const onCancel = () => finish(false);

    // While held, the whole app shows the grabbing hand and ignores selection.
    const { cursor, userSelect } = document.body.style;
    document.body.style.cursor = "grabbing";
    document.body.style.userSelect = "none";
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    return () => {
      document.body.style.cursor = cursor;
      document.body.style.userSelect = userSelect;
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onCancel);
    };
  }, [draggingId, items]);

  const rowRef = useCallback(
    (id: T) => (element: HTMLElement | null) => {
      if (element) rows.current.set(id, element);
      else rows.current.delete(id);
    },
    [],
  );

  const handleProps = (id: T) => ({
    onPointerDown: (event: PointerEvent) => {
      if (event.button !== 0) return;
      const height = rows.current.get(id)?.getBoundingClientRect().height;
      if (!height) return;
      event.preventDefault();
      const startIndex = items.indexOf(id);
      latest.current = {
        id,
        startIndex,
        startY: event.clientY,
        step: height,
        offset: 0,
        target: startIndex,
      };
      setDrag(latest.current);
    },
  });

  const rowStyle = (id: T): CSSProperties | undefined => {
    if (!drag) return undefined;
    if (id === drag.id) {
      return {
        transform: `translateY(${drag.offset}px) scale(1.02)`,
        transition: "none",
        zIndex: 20,
      };
    }
    const index = items.indexOf(id);
    let shift = 0;
    if (drag.startIndex < drag.target) {
      if (index > drag.startIndex && index <= drag.target) shift = -drag.step;
    } else if (index < drag.startIndex && index >= drag.target) {
      shift = drag.step;
    }
    return {
      transform: `translateY(${shift}px)`,
      transition: "transform 150ms ease-out",
    };
  };

  return {
    order: held ?? items,
    draggingId,
    rowRef,
    rowStyle,
    handleProps,
  };
}
