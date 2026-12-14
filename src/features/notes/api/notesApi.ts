import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";

import { noteErrorSchema, noteSchema, type Note } from "../schemas/noteSchema";

/** Turns a rejected `invoke` into a readable Error. */
function toError(reason: unknown): Error {
  const parsed = noteErrorSchema.safeParse(reason);
  if (parsed.success) {
    return new Error(`${parsed.data.kind}: ${parsed.data.message}`);
  }
  return reason instanceof Error ? reason : new Error(String(reason));
}

export async function getNote(id: string): Promise<Note> {
  try {
    return noteSchema.parse(await invoke("get_note", { id }));
  } catch (reason) {
    throw toError(reason);
  }
}

export async function updateNoteContent(id: string, content: string): Promise<void> {
  try {
    await invoke("update_note", { id, content });
  } catch (reason) {
    throw toError(reason);
  }
}

/** Opens a link from a note in the user's default browser. */
export async function openExternalLink(href: string): Promise<void> {
  await openUrl(href);
}
