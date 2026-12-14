import type { ComponentProps } from "react";

import { cn } from "@/shared/lib/utils";
import { NOTE_BACKGROUND } from "@/shared/lib/noteColorClasses";
import type { NoteColor } from "@/shared/lib/noteColors";

interface ColorSwatchProps extends Omit<ComponentProps<"button">, "color"> {
  color: NoteColor;
  selected?: boolean;
}

/** A small round color button. */
export function ColorSwatch({
  color,
  selected = false,
  className,
  ...props
}: ColorSwatchProps) {
  return (
    <button
      type="button"
      aria-pressed={selected}
      className={cn(
        "size-4 shrink-0 rounded-full ring-1 ring-current/40 transition-all duration-150 outline-none hover:scale-110 motion-safe:active:scale-95 focus-visible:ring-2 focus-visible:ring-current",
        NOTE_BACKGROUND[color],
        selected && "ring-2 ring-current",
        className,
      )}
      {...props}
    />
  );
}
