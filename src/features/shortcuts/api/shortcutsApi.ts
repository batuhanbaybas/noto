import { invoke } from "@tauri-apps/api/core";

import { toCommandError } from "@/shared/lib/commandError";

import { bindingsSchema, type Binding } from "../schemas/bindingSchema";

async function call<T>(run: () => Promise<T>): Promise<T> {
  try {
    return await run();
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export function listShortcuts(): Promise<Binding[]> {
  return call(async () => bindingsSchema.parse(await invoke("list_shortcuts")));
}

/** Pass `null` to turn the shortcut off. Resolves to the updated list. */
export function setShortcut(
  action: string,
  accelerator: string | null,
): Promise<Binding[]> {
  return call(async () =>
    bindingsSchema.parse(await invoke("set_shortcut", { action, accelerator })),
  );
}

export function resetShortcut(action: string): Promise<Binding[]> {
  return call(async () =>
    bindingsSchema.parse(await invoke("reset_shortcut", { action })),
  );
}

/** Pauses every shortcut while the user records a new one. */
export function suspendShortcuts(): Promise<void> {
  return call(() => invoke("suspend_shortcuts"));
}

export function resumeShortcuts(): Promise<void> {
  return call(() => invoke("resume_shortcuts"));
}
