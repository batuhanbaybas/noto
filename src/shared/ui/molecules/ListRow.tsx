import type { ReactNode } from "react";

import type { NoteColor } from "@/shared/lib/noteColors";

import { ColorDot } from "../atoms";

interface ListRowProps {
  color: NoteColor;
  title: string;
  /** One line of supporting text under the title. */
  preview?: string;
  /** Small secondary line, e.g. when the note was edited. */
  meta: ReactNode;
  /** Short status shown next to the title, e.g. "Hidden". */
  badge?: string;
  /** Buttons on the right. */
  actions: ReactNode;
  /** Position in the list; later rows fade in a little after earlier ones. */
  index?: number;
}

const STAGGER_MS = 30;
const MAX_STAGGER_STEPS = 10;

/** One row of a note list: color, text, and actions. */
export function ListRow({
  color,
  title,
  preview,
  meta,
  badge,
  actions,
  index = 0,
}: ListRowProps) {
  return (
    <li
      style={{
        animationDelay: `${Math.min(index, MAX_STAGGER_STEPS) * STAGGER_MS}ms`,
      }}
      className="flex items-center gap-3 border-b px-4 py-3 transition-colors duration-150 hover:bg-accent/50 motion-safe:animate-in motion-safe:duration-300 motion-safe:fill-mode-backwards motion-safe:fade-in motion-safe:slide-in-from-bottom-1"
    >
      <ColorDot color={color} className="size-4" />
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <p className="truncate text-sm font-medium">{title}</p>
          {badge ? (
            <span className="shrink-0 rounded bg-muted px-1.5 py-0.5 text-[0.65rem] font-medium text-muted-foreground uppercase">
              {badge}
            </span>
          ) : null}
        </div>
        {preview ? (
          <p className="truncate text-xs text-muted-foreground">{preview}</p>
        ) : null}
        <p className="text-xs text-muted-foreground/80">{meta}</p>
      </div>
      <div className="flex shrink-0 gap-1">{actions}</div>
    </li>
  );
}
