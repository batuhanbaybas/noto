import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type PointerEvent,
} from "react";

interface ReorderDrag<T extends string> {
  /** Items in the order to show: the live order while dragging. */
  order: readonly T[];
  draggingId: T | null;
  /** Attach to each row so its position can be measured. */
  rowRef: (id: T) => (element: HTMLElement | null) => void;
  /** Attach to a row's drag handle. */
  handleProps: (id: T) => { onPointerDown: (event: PointerEvent) => void };
}

/**
 * Drag-to-reorder for a vertical list, using pointer events (no dependency).
 * Native HTML5 drag and drop is avoided because the webview intercepts it.
 * `onCommit` receives the new order once, when the pointer is released.
 */
export function useReorderDrag<T extends string>(
  items: readonly T[],
  onCommit: (order: T[]) => void,
): ReorderDrag<T> {
  const [draft, setDraft] = useState<T[] | null>(null);
  const [draggingId, setDraggingId] = useState<T | null>(null);
  const rows = useRef(new Map<T, HTMLElement>());
  const latest = useRef<T[] | null>(null);
  const commit = useRef(onCommit);
  commit.current = onCommit;

  useEffect(() => {
    if (draggingId === null) return;

    const onMove = (event: globalThis.PointerEvent) => {
      const current = latest.current;
      if (!current) return;
      // The row slot under the pointer, by the centres of the other rows.
      let target = 0;
      for (const id of current) {
        if (id === draggingId) continue;
        const box = rows.current.get(id)?.getBoundingClientRect();
        if (box && event.clientY > box.top + box.height / 2) target += 1;
      }
      if (current.indexOf(draggingId) === target) return;
      const next = current.filter((id) => id !== draggingId);
      next.splice(target, 0, draggingId);
      latest.current = next;
      setDraft(next);
    };

    const finish = (apply: boolean) => {
      const result = latest.current;
      latest.current = null;
      setDraft(null);
      setDraggingId(null);
      if (apply && result && result.join() !== items.join()) {
        commit.current(result);
      }
    };
    const onUp = () => finish(true);
    const onCancel = () => finish(false);

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onCancel);
    return () => {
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
      event.preventDefault();
      latest.current = [...items];
      setDraft([...items]);
      setDraggingId(id);
    },
  });

  return { order: draft ?? items, draggingId, rowRef, handleProps };
}
