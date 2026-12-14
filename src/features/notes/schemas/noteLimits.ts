/** Keep in sync with `src-tauri/src/notes/model.rs`. */
export const NOTE_MAX_CHARS = 200;
export const NOTE_MAX_LINES = 10;

/** Counts characters like Rust does (code points, not UTF-16 units). */
export function noteLength(text: string): number {
  return Array.from(text).length;
}

export function fitsNoteLimits(text: string): boolean {
  return (
    noteLength(text) <= NOTE_MAX_CHARS &&
    text.split("\n").length <= NOTE_MAX_LINES
  );
}
