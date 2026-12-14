import { listen } from "@tauri-apps/api/event";

import { appPageSchema, type AppPage } from "./appPages";

/**
 * Calls `handler` when Rust asks the main window to show another page, e.g.
 * from the tray menu while the window is already open.
 */
export function onNavigateRequest(
  handler: (page: AppPage) => void,
): Promise<() => void> {
  return listen<unknown>("app:navigate", ({ payload }) => {
    const page = appPageSchema.safeParse(payload);
    if (page.success) handler(page.data);
  });
}
