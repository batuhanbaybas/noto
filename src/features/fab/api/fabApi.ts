import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { toCommandError } from "@/shared/lib/commandError";

import {
  directionSchema,
  fabSettingsSchema,
  fabStatusSchema,
  type Direction,
  type FabSettings,
  type FabStatus,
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

/** Shows the hover hint next to the button (it has its own window). */
export async function showFabTip(): Promise<void> {
  try {
    await invoke("fab_show_tip");
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export async function hideFabTip(): Promise<void> {
  try {
    await invoke("fab_hide_tip");
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Calls `handler` each time the hint window is shown. */
export function onFabTipShown(handler: () => void): Promise<() => void> {
  return listen("fab-tip-show", handler);
}

export async function runQuickAction(action: QuickAction): Promise<void> {
  try {
    await invoke("fab_run_action", { action });
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Tucks the button away for a short while; it comes back by itself. */
export async function hideFab(): Promise<void> {
  try {
    await invoke("fab_hide");
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export async function getFabSettings(): Promise<FabSettings> {
  try {
    return fabSettingsSchema.parse(await invoke("fab_get_settings"));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Saves the settings and resolves to what was saved. */
export async function updateFabSettings(
  settings: FabSettings,
): Promise<FabSettings> {
  try {
    return fabSettingsSchema.parse(
      await invoke("fab_update_settings", { settings }),
    );
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Calls `handler` whenever the settings change (the event is sent by Rust). */
export function onFabSettingsChanged(handler: () => void): Promise<() => void> {
  return listen("fab-settings-changed", handler);
}

/** Calls `handler` when the button's window loses focus (user clicked away). */
export async function onFabBlur(handler: () => void): Promise<() => void> {
  return getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (!focused) handler();
  });
}

export async function getFabStatus(): Promise<FabStatus> {
  try {
    return fabStatusSchema.parse(await invoke("fab_get_status"));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Turns the button on or off; remembered across restarts. */
export async function setFabEnabled(enabled: boolean): Promise<FabStatus> {
  try {
    return fabStatusSchema.parse(await invoke("fab_set_enabled", { enabled }));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Brings back a button that was tucked away, without waiting. */
export async function revealFab(): Promise<FabStatus> {
  try {
    return fabStatusSchema.parse(await invoke("fab_reveal"));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Calls `handler` when the button is turned on/off or tucked away/shown. */
export function onFabStateChanged(handler: () => void): Promise<() => void> {
  return listen("fab-state-changed", handler);
}
