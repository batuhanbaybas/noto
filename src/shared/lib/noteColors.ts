/** Color keys a note can have. Mirrors the `note_colors` table. */
export const NOTE_COLORS = [
  "yellow",
  "pink",
  "green",
  "blue",
  "purple",
  "orange",
  "gray",
  "charcoal",
  "navy",
  "forest",
  "wine",
] as const;

export type NoteColor = (typeof NOTE_COLORS)[number];
