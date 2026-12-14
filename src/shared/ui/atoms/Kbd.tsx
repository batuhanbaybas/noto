import type { ComponentProps } from "react";

import { cn } from "@/shared/lib/utils";

/** A single key cap, e.g. ⌘ or N. */
export function Kbd({ className, ...props }: ComponentProps<"kbd">) {
  return (
    <kbd
      className={cn(
        "inline-flex h-6 min-w-6 items-center justify-center rounded border bg-muted px-1.5 font-mono text-xs font-medium text-foreground shadow-xs",
        className,
      )}
      {...props}
    />
  );
}
