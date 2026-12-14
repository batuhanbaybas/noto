import { NOTE_COLORS, type NoteColor } from "@/shared/lib/noteColors";

import { ColorSwatch } from "../atoms";

interface ColorPickerProps {
  value: NoteColor;
  onChange: (color: NoteColor) => void;
}

/** Row of swatches to choose a note color. */
export function ColorPicker({ value, onChange }: ColorPickerProps) {
  return (
    <div
      role="group"
      aria-label="Note color"
      className="flex items-center gap-1.5"
    >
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
