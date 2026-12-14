import type { ReactNode } from "react";
import { cva } from "class-variance-authority";

import type { NoteColor } from "@/shared/lib/noteColors";

const frameVariants = cva(
  "flex h-screen w-screen flex-col overflow-hidden rounded-2xl text-note-foreground",
  {
    variants: {
      color: {
        yellow: "bg-note-yellow",
        pink: "bg-note-pink",
        green: "bg-note-green",
        blue: "bg-note-blue",
        purple: "bg-note-purple",
        orange: "bg-note-orange",
        gray: "bg-note-gray",
      } satisfies Record<NoteColor, string>,
    },
    defaultVariants: { color: "yellow" },
  },
);

interface NoteWindowFrameProps {
  color: NoteColor;
  children: ReactNode;
  /** Optional slim status line below the body (e.g. save errors). */
  footer?: ReactNode;
}

/** Layout of a floating note window: a drag area on top and a body slot. */
export function NoteWindowFrame({ color, children, footer }: NoteWindowFrameProps) {
  return (
    <div className={frameVariants({ color })}>
      <div data-tauri-drag-region className="h-7 shrink-0 bg-black/5" />
      <main className="min-h-0 flex-1 overflow-auto p-3">{children}</main>
      {footer}
    </div>
  );
}
