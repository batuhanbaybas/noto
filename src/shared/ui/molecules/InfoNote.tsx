import type { ReactNode } from "react";
import { Info, TriangleAlert } from "lucide-react";

import { cn } from "@/shared/lib/utils";

interface InfoNoteProps {
  /** `info` explains something; `notice` points out a state worth noticing. */
  variant?: "info" | "notice";
  children: ReactNode;
  className?: string;
}

const STYLES = {
  info: "border-primary/20 bg-primary/5 text-foreground",
  notice:
    "border-amber-500/30 bg-amber-500/10 text-foreground [&_svg]:text-amber-600 dark:[&_svg]:text-amber-400",
} as const;

/** A short explanation with an icon, used for hints inside settings. */
export function InfoNote({
  variant = "info",
  children,
  className,
}: InfoNoteProps) {
  const Icon = variant === "notice" ? TriangleAlert : Info;
  return (
    <div
      role="note"
      className={cn(
        "flex items-start gap-2.5 rounded-lg border px-3 py-2.5 text-xs leading-relaxed",
        STYLES[variant],
        className,
      )}
    >
      <Icon aria-hidden className="mt-0.5 size-4 shrink-0 text-primary" />
      <div className="min-w-0">{children}</div>
    </div>
  );
}
