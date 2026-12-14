import { invoke } from "@tauri-apps/api/core";

import type { AppWindow } from "./appWindows";
import { toCommandError } from "./commandError";

/** Opens another app window, or brings it to the front if it is open. */
export async function openAppWindow(window: AppWindow): Promise<void> {
  try {
    await invoke("open_app_window", { window });
  } catch (reason) {
    throw toCommandError(reason);
  }
}
