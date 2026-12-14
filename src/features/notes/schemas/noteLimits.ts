/**
 * Product limits that keep a note readable without scrolling in the default
 * window. Enforced by the editor on the visible text, because the markdown
 * source is longer than what the user sees (`**`, `#`, ...). The backend only
 * guards the stored size (see `src-tauri/src/notes/model.rs`).
 */
export const NOTE_MAX_CHARS = 200;
export const NOTE_MAX_BLOCKS = 10;
