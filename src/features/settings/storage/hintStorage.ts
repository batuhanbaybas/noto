/**
 * Remembers that the "grab here" hint on the menu items was shown, so the
 * animation plays once and not on every visit. A per-device preference, so it
 * lives in the webview's localStorage like the theme.
 */
const DRAG_HINT_KEY = "noto.dragHintSeen";

export function wasDragHintSeen(): boolean {
  try {
    return localStorage.getItem(DRAG_HINT_KEY) === "1";
  } catch {
    return false;
  }
}

export function markDragHintSeen(): void {
  try {
    localStorage.setItem(DRAG_HINT_KEY, "1");
  } catch {
    // Storage unavailable: the hint may play again next time, which is fine.
  }
}
