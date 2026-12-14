import { Button } from "@/shared/ui/atoms";
import { ShortcutField } from "@/shared/ui/molecules";

import type { Binding } from "../../schemas/bindingSchema";

interface ShortcutRowProps {
  binding: Binding;
  recording: boolean;
  error: string | null;
  onStartRecording: () => void;
  onCancelRecording: () => void;
  onRecorded: (accelerator: string) => void;
  onTurnOff: () => void;
  onReset: () => void;
}

export function ShortcutRow({
  binding,
  recording,
  error,
  onStartRecording,
  onCancelRecording,
  onRecorded,
  onTurnOff,
  onReset,
}: ShortcutRowProps) {
  const unavailable =
    binding.accelerator !== null && !binding.active && !recording;

  return (
    <li className="space-y-2 border-b px-4 py-3">
      <div className="flex items-center justify-between gap-4">
        <div className="min-w-0">
          <p className="text-sm font-medium">{binding.label}</p>
          <p className="text-xs text-muted-foreground">{binding.description}</p>
        </div>
        <ShortcutField
          accelerator={binding.accelerator}
          recording={recording}
          onRecorded={onRecorded}
          onCancel={onCancelRecording}
        />
      </div>

      <div className="flex justify-end gap-1">
        {recording ? (
          <Button size="sm" variant="outline" onClick={onCancelRecording}>
            Cancel
          </Button>
        ) : (
          <>
            <Button size="sm" variant="outline" onClick={onStartRecording}>
              Change
            </Button>
            {binding.accelerator !== null ? (
              <Button size="sm" variant="ghost" onClick={onTurnOff}>
                Turn off
              </Button>
            ) : null}
            {!binding.isDefault ? (
              <Button size="sm" variant="ghost" onClick={onReset}>
                Reset to default
              </Button>
            ) : null}
          </>
        )}
      </div>

      {unavailable ? (
        <p role="alert" className="text-xs text-destructive">
          Not active: this combination is used by the system or another app.
          Choose a different one.
        </p>
      ) : null}
      {error ? (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      ) : null}
    </li>
  );
}
