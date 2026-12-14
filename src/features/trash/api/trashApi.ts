import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import { toCommandError } from "@/shared/lib/commandError";

import {
  deletedNotesSchema,
  type DeletedNote,
} from "../schemas/deletedNoteSchema";

/** Emitted by the backend whenever "Recently Deleted" changes. */
const TRASH_CHANGED_EVENT = "notes:trash-changed";

async function call<T>(run: () => Promise<T>): Promise<T> {
  try {
    return await run();
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export function listDeletedNotes(query: string): Promise<DeletedNote[]> {
  return call(async () =>
    deletedNotesSchema.parse(await invoke("list_deleted_notes", { query })),
  );
}

/** Restores a note and opens its window. */
export function restoreNote(id: string): Promise<void> {
  return call(() => invoke("restore_note", { id }));
}

/** Permanently deletes one note. Cannot be undone. */
export function purgeNote(id: string): Promise<void> {
  return call(() => invoke("purge_note", { id }));
}

/** Permanently deletes every note in Recently Deleted. Cannot be undone. */
export function emptyTrash(): Promise<void> {
  return call(async () => {
    await invoke("empty_trash");
  });
}

/** Subscribes to trash changes. Returns a function that unsubscribes. */
export async function onTrashChanged(handler: () => void): Promise<() => void> {
  return listen(TRASH_CHANGED_EVENT, handler);
}
