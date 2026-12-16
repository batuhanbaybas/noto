import { invoke } from "@tauri-apps/api/core";

import { toCommandError } from "@/shared/lib/commandError";

import { platformSchema, type Platform } from "../schemas/platformSchema";

export async function getPlatform(): Promise<Platform> {
  try {
    return platformSchema.parse(await invoke("tutorial_get_platform"));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export async function openTutorial(): Promise<void> {
  try {
    await invoke("tutorial_open");
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Closes the tutorial window, opening a new note first if `createNote`. */
export async function finishTutorial(createNote: boolean): Promise<void> {
  try {
    await invoke("tutorial_finish", { createNote });
  } catch (reason) {
    throw toCommandError(reason);
  }
}
