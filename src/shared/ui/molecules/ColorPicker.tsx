import { NOTE_COLORS, type NoteColor } from "@/shared/lib/noteColors";

import { ColorSwatch } from "../atoms";

interface ColorPickerProps {
  /** `null` when no color is selected. */
  value: NoteColor | null;
  onChange: (color: NoteColor) => void;
}

/** Row of swatches to choose a color from the note palette. */
export function ColorPicker({ value, onChange }: ColorPickerProps) {
  return (
    <div role="group" aria-label="Color" className="flex items-center gap-1.5">
      {NOTE_COLORS.map((color) => (
        <ColorSwatch
          key={color}
          color={color}
          selected={color === value}
          aria-label={color}
          title={color}
          onClick={() => onChange(color)}
        />
      ))}
    </div>
  );
}
