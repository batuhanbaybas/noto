import { useEffect, useState } from "react";

import {
  captureAccelerator,
  formatAccelerator,
} from "@/shared/lib/accelerator";
import { cn } from "@/shared/lib/utils";

import { Kbd } from "../atoms";

interface ShortcutFieldProps {
  /** Current shortcut, or null when turned off. */
  accelerator: string | null;
  /** While true the field listens for a new key combination. */
  recording: boolean;
  onRecorded: (accelerator: string) => void;
  /** Escape was pressed, or the window lost focus. */
  onCancel: () => void;
}

/** Shows a shortcut as key caps and records a new one when asked to. */
export function ShortcutField({
  accelerator,
  recording,
  onRecorded,
  onCancel,
}: ShortcutFieldProps) {
  const [hint, setHint] = useState<string | null>(null);

  useEffect(() => {
    if (!recording) return;
    setHint(null);

    const onKeyDown = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.repeat) return;
      if (event.key === "Escape") return onCancel();
      const result = captureAccelerator(event);
      if (result.kind === "accelerator") onRecorded(result.value);
      else if (result.kind === "invalid") setHint(result.reason);
    };
    // Capture phase, so nothing else on the page reacts to the keys.
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("blur", onCancel);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("blur", onCancel);
    };
  }, [recording, onRecorded, onCancel]);

  return (
    <div
      aria-live="polite"
      className={cn(
        "flex min-h-9 min-w-40 items-center gap-1 rounded-md px-2",
        recording && "border border-dashed border-ring bg-accent/40",
      )}
    >
      {recording ? (
        <span className="text-xs text-muted-foreground">
          {hint ?? "Press the new shortcut… (Esc to cancel)"}
        </span>
      ) : accelerator ? (
        formatAccelerator(accelerator).map((label, index) => (
          <Kbd key={`${label}-${index}`}>{label}</Kbd>
        ))
      ) : (
        <span className="text-xs text-muted-foreground">Not set</span>
      )}
    </div>
  );
}
