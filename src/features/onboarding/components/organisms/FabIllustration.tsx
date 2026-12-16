import { X } from "lucide-react";

import { QUICK_ACTIONS } from "@/features/fab";
import { cn } from "@/shared/lib/utils";

const RADIUS = 136;

/** The floating button with its menu open and "New note" pointed out. */
export function FabIllustration() {
  const step = 90 / Math.max(QUICK_ACTIONS.length - 1, 1);
  return (
    <div className="relative h-60 w-64">
      {QUICK_ACTIONS.map(({ action, label, Icon }, index) => {
        const angle = ((90 - index * step) * Math.PI) / 180;
        const target = action === "new_note";
        return (
          <span
            key={action}
            className={cn(
              "absolute flex size-10 translate-1/2 items-center justify-center rounded-full bg-background text-foreground [&>svg]:size-4",
              target &&
                "bg-note-yellow text-note-ink ring-3 ring-note-ink",
            )}
            style={{
              right: 34 + Math.round(RADIUS * Math.cos(angle)),
              bottom: 34 + Math.round(RADIUS * Math.sin(angle)),
            }}
          >
            <Icon />
            {target ? (
              <span className="absolute bottom-13 left-1/2 -translate-x-1/2 text-xs font-medium whitespace-nowrap text-foreground">
                {label}
              </span>
            ) : null}
          </span>
        );
      })}
      <span className="absolute right-2.5 bottom-2.5 flex size-12 items-center justify-center rounded-full bg-note-ink text-note-yellow">
        <X className="size-6" />
      </span>
    </div>
  );
}
