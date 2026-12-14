import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";

import type { NoteColor } from "@/shared/lib/noteColors";
import { z } from "zod";

import { toCommandError } from "@/shared/lib/commandError";
import { noteSchema, type Note } from "../schemas/noteSchema";

export async function getNote(id: string): Promise<Note> {
  try {
    return noteSchema.parse(await invoke("get_note", { id }));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export async function updateNoteContent(
  id: string,
  content: string,
): Promise<void> {
  try {
    await invoke("update_note", { id, content });
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Opens a link from a note in the user's default browser. */
export async function openExternalLink(href: string): Promise<void> {
  await openUrl(href);
}

export async function setNoteColor(
  id: string,
  color: NoteColor,
): Promise<void> {
  try {
    await invoke("set_note_color", { id, color });
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Hides this note's window. The note stays saved; "Show / Hide Notes" brings it back. */
export async function hideNoteWindow(): Promise<void> {
  await getCurrentWindow().hide();
}

/** Permanently deletes the note; the backend also closes its window. */
export async function deleteNote(id: string): Promise<void> {
  try {
    await invoke("delete_note", { id });
  } catch (reason) {
    throw toCommandError(reason);
  }
}

const boolSchema = z.boolean();

/** Whether the note's window stays above other windows (saved per device). */
export async function getAlwaysOnTop(id: string): Promise<boolean> {
  try {
    return boolSchema.parse(await invoke("get_note_always_on_top", { id }));
  } catch (reason) {
    throw toCommandError(reason);
  }
}

export async function setAlwaysOnTop(
  id: string,
  value: boolean,
): Promise<void> {
  try {
    await invoke("set_note_always_on_top", { id, value });
  } catch (reason) {
    throw toCommandError(reason);
  }
}

/** Fires when any note window opens, closes, or changes its pin state. */
export async function onNoteWindowsChanged(
  handler: () => void,
): Promise<() => void> {
  return listen("windows:notes-changed", handler);
}
