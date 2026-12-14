import type { ReactNode } from "react";

import { NOTE_BACKGROUND, NOTE_TEXT } from "@/shared/lib/noteColorClasses";
import type { NoteColor } from "@/shared/lib/noteColors";
import { cn } from "@/shared/lib/utils";

interface NoteWindowFrameProps {
  color: NoteColor;
  children: ReactNode;
  /** Controls on the left of the title bar. Shown on hover or keyboard focus. */
  toolbarStart?: ReactNode;
  /** Controls on the right of the title bar. Shown on hover or keyboard focus. */
  toolbarEnd?: ReactNode;
  /** Optional slim status line below the body (e.g. save errors). */
  footer?: ReactNode;
  /** Plays a short highlight so the user can spot the window. */
  revealing?: boolean;
  onRevealEnd?: () => void;
}

const REVEAL =
  "opacity-0 transition-opacity duration-150 group-hover/note:opacity-100 focus-within:opacity-100";

/**
 * Layout of a floating note window: a quiet title bar that doubles as the drag
 * area, and a body slot. Controls stay hidden until the pointer or keyboard
 * focus is on the note, so the text is what the user sees.
 */
export function NoteWindowFrame({
  color,
  children,
  toolbarStart,
  toolbarEnd,
  footer,
  revealing = false,
  onRevealEnd,
}: NoteWindowFrameProps) {
  return (
    <div
      onAnimationEnd={onRevealEnd}
      className={cn(
        revealing && "motion-safe:animate-note-reveal",
        "group/note flex transition-colors duration-300 h-screen w-screen flex-col overflow-hidden rounded-2xl ring-1 ring-current/15 ring-inset",
        NOTE_BACKGROUND[color],
        NOTE_TEXT[color],
      )}
    >
      <div
        data-tauri-drag-region
        className="relative flex h-8 shrink-0 items-center justify-between px-3"
      >
        {/* Grip hint: tells the user the bar can be dragged. */}
        <span
          aria-hidden
          className="pointer-events-none absolute inset-x-0 top-2.5 mx-auto h-1 w-8 rounded-full bg-current/20"
        />
        <div className={cn("relative", REVEAL)}>{toolbarStart}</div>
        <div className={cn("relative", REVEAL)}>{toolbarEnd}</div>
      </div>
      <main className="min-h-0 flex-1 overflow-auto px-4 pt-1 pb-2">
        {children}
      </main>
      {footer}
    </div>
  );
}
