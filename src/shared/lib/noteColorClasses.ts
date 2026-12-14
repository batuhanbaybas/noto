import type { NoteColor } from "./noteColors";

/**
 * Background class per note color. Full class names must appear literally so
 * Tailwind can detect them. This is the single place that maps colors to
 * classes; the frame and the swatches both use it.
 */
export const NOTE_BACKGROUND: Record<NoteColor, string> = {
  yellow: "bg-note-yellow",
  pink: "bg-note-pink",
  green: "bg-note-green",
  blue: "bg-note-blue",
  purple: "bg-note-purple",
  orange: "bg-note-orange",
  gray: "bg-note-gray",
  charcoal: "bg-note-charcoal",
  navy: "bg-note-navy",
  forest: "bg-note-forest",
  wine: "bg-note-wine",
};

/**
 * Readable text class for each background: dark ink on light notes, light
 * paper on dark notes. Derived from the color key, so only the key is stored.
 */
export const NOTE_TEXT: Record<NoteColor, string> = {
  yellow: "text-note-ink",
  pink: "text-note-ink",
  green: "text-note-ink",
  blue: "text-note-ink",
  purple: "text-note-ink",
  orange: "text-note-ink",
  gray: "text-note-ink",
  charcoal: "text-note-paper",
  navy: "text-note-paper",
  forest: "text-note-paper",
  wine: "text-note-paper",
};
