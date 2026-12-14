import type { ComponentProps } from "react";

import { cn } from "@/shared/lib/utils";

/** Native range input, styled with the theme's accent. */
export function Slider({ className, ...props }: ComponentProps<"input">) {
  return (
    <input
      type="range"
      className={cn(
        "h-2 w-full cursor-pointer accent-primary disabled:cursor-not-allowed disabled:opacity-50",
        className,
      )}
      {...props}
    />
  );
}
