import type { CSSProperties } from "react";

import { cn } from "@/shared/lib/utils";

interface HintBubbleProps {
  title: string;
  description?: string;
  className?: string;
  style?: CSSProperties;
}

/** A readable floating hint: a bold title and an optional second line. */
export function HintBubble({
  title,
  description,
  className,
  style,
}: HintBubbleProps) {
  return (
    <div
      role="tooltip"
      style={style}
      className={cn(
        "pointer-events-none rounded-xl border bg-popover px-3.5 py-2.5 text-popover-foreground shadow-lg motion-safe:animate-in motion-safe:duration-150 motion-safe:fade-in",
        className,
      )}
    >
      <p className="text-sm leading-tight font-semibold">{title}</p>
      {description ? (
        <p className="mt-1 text-xs leading-snug text-muted-foreground">
          {description}
        </p>
      ) : null}
    </div>
  );
}
