import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { toCommandError } from "@/shared/lib/commandError";

import {
  directionSchema,
  type Direction,
  type QuickAction,
} from "../schemas/fabSchema";

/** Grows or shrinks the window; returns which way the fan opens. */
export async function setFabExpanded(expanded: boolean): Promise<Direction> {
  try {
    return directionSchema.parse(
      await invoke("fab_set_expanded", { expanded }),
    );
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export async function runQuickAction(action: QuickAction): Promise<void> {
  try {
    await invoke("fab_run_action", { action });
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Lets the user drag the button by handing the mouse to the OS. */
export function startFabDrag(): Promise<void> {
  return getCurrentWindow().startDragging();
}

/** Calls `handler` when the button's window loses focus (user clicked away). */
export async function onFabBlur(handler: () => void): Promise<() => void> {
  return getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (!focused) handler();
  });
}
