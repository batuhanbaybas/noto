import { NOTE_BACKGROUND } from "@/shared/lib/noteColorClasses";
import type { NoteColor } from "@/shared/lib/noteColors";
import { cn } from "@/shared/lib/utils";

interface ColorDotProps {
  color: NoteColor;
  className?: string;
}

/** Small non-interactive color marker (use ColorSwatch for a clickable one). */
export function ColorDot({ color, className }: ColorDotProps) {
  return (
    <span
      aria-hidden
      className={cn(
        "inline-block size-3 shrink-0 rounded-full ring-1 ring-black/20",
        NOTE_BACKGROUND[color],
        className,
      )}
    />
  );
}
