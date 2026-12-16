import type { ReactNode } from "react";

import { NOTE_BACKGROUND, NOTE_TEXT } from "@/shared/lib/noteColorClasses";
import type { NoteColor } from "@/shared/lib/noteColors";
import { cn } from "@/shared/lib/utils";
import { Logo } from "../atoms";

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
  /** Keeps the title bar controls visible without hover, e.g. in a preview. */
  toolbarVisible?: boolean;
  /** Placement overrides; by default the frame fills its window. */
  className?: string;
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
  toolbarVisible = false,
  className,
}: NoteWindowFrameProps) {
  const controls = cn("relative", !toolbarVisible && REVEAL);
  return (
    <div
      onAnimationEnd={onRevealEnd}
      className={cn(
        revealing && "motion-safe:animate-note-reveal",
        "group/note flex transition-colors duration-300 h-screen w-screen flex-col overflow-hidden rounded-2xl ring-1 ring-current/15 ring-inset",
        NOTE_BACKGROUND[color],
        NOTE_TEXT[color],
        className,
      )}
    >
      <div
        data-tauri-drag-region
        className="relative flex h-8 shrink-0 items-center justify-between px-3"
      >
        {/* Brand mark; clicks fall through so the bar stays draggable. */}
        <Logo className="pointer-events-none absolute inset-0 m-auto opacity-40" />
        <div className={controls}>{toolbarStart}</div>
        <div className={controls}>{toolbarEnd}</div>
      </div>
      <main className="min-h-0 flex-1 overflow-auto px-4 pt-1 pb-2">
        {children}
      </main>
      {footer}
    </div>
  );
}
