import { useCallback, useEffect, useState } from "react";
import { useSuspenseQuery } from "@tanstack/react-query";

import { ThemeToggle } from "@/features/settings";
import { ListWindowLayout } from "@/shared/ui/templates";

import { resumeShortcuts, suspendShortcuts } from "../../api/shortcutsApi";
import {
  useResetShortcut,
  useSetShortcut,
} from "../../queries/shortcutMutations";
import { shortcutQueries } from "../../queries/shortcutQueries";
import { ShortcutRow } from "./ShortcutRow";

/** "kind: message" from the backend becomes just the message. */
function readableMessage(error: Error): string {
  return error.message.replace(/^[A-Za-z]+: /, "");
}

/** Lists the global shortcuts and lets the user change, turn off, or reset them. */
export function ShortcutsWindow() {
  const { data: bindings } = useSuspenseQuery(shortcutQueries.list());
  const setShortcut = useSetShortcut();
  const resetShortcut = useResetShortcut();
  const [recording, setRecording] = useState<string | null>(null);
  const [errors, setErrors] = useState<Record<string, string>>({});

  // Shortcuts are paused while recording. Make sure they always come back.
  useEffect(
    () => () => {
      void resumeShortcuts().catch(() => undefined);
    },
    [],
  );

  const reportError = (action: string) => (error: Error) =>
    setErrors((current) => ({ ...current, [action]: readableMessage(error) }));
  const clearError = (action: string) =>
    setErrors((current) => ({ ...current, [action]: "" }));

  const stopRecording = useCallback(() => {
    setRecording(null);
    void resumeShortcuts().catch(() => undefined);
  }, []);

  return (
    <ListWindowLayout
      headerActions={<ThemeToggle />}
      title="Keyboard Shortcuts"
      footer={
        <p className="shrink-0 border-t px-4 py-2 text-xs text-muted-foreground">
          Shortcuts work in any app while noto is running. They are saved on
          this device.
        </p>
      }
    >
      <ul>
        {bindings.map((binding) => (
          <ShortcutRow
            key={binding.action}
            binding={binding}
            recording={recording === binding.action}
            error={errors[binding.action] || null}
            onStartRecording={() => {
              clearError(binding.action);
              setRecording(binding.action);
              void suspendShortcuts().catch(() => undefined);
            }}
            onCancelRecording={stopRecording}
            onRecorded={(accelerator) => {
              setRecording(null);
              setShortcut.mutate(
                { action: binding.action, accelerator },
                {
                  onSuccess: () => clearError(binding.action),
                  onError: reportError(binding.action),
                  onSettled: () =>
                    void resumeShortcuts().catch(() => undefined),
                },
              );
            }}
            onTurnOff={() =>
              setShortcut.mutate(
                { action: binding.action, accelerator: null },
                {
                  onSuccess: () => clearError(binding.action),
                  onError: reportError(binding.action),
                },
              )
            }
            onReset={() =>
              resetShortcut.mutate(binding.action, {
                onSuccess: () => clearError(binding.action),
                onError: reportError(binding.action),
              })
            }
          />
        ))}
      </ul>
    </ListWindowLayout>
  );
}
