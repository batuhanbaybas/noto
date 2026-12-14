import { useSuspenseQuery } from "@tanstack/react-query";

import { useState } from "react";
import { Pin, Trash2, X } from "lucide-react";

import { Button } from "@/shared/ui/atoms";
import { ColorPicker, ConfirmBar, RichTextEditor } from "@/shared/ui/molecules";
import { NoteWindowFrame } from "@/shared/ui/templates";

import { hideNote, openExternalLink } from "../../api/notesApi";
import { useAlwaysOnTop } from "../../hooks/useAlwaysOnTop";
import { useReveal } from "../../hooks/useReveal";
import { useNoteDraft } from "../../hooks/useNoteDraft";
import { useDeleteNote, useUpdateNoteColor } from "../../queries/noteMutations";
import { noteQueries } from "../../queries/noteQueries";
import { NOTE_MAX_BLOCKS, NOTE_MAX_CHARS } from "../../schemas/noteLimits";

interface NoteWindowProps {
  noteId: string;
}

/** Note window content bound to the note's data. */
export function NoteWindow({ noteId }: NoteWindowProps) {
  const { data: note } = useSuspenseQuery(noteQueries.detail(noteId));
  const { update, flush, isEmpty, saveFailed } = useNoteDraft(note);
  const [confirmingDelete, setConfirmingDelete] = useState(false);
  const deletion = useDeleteNote();
  const { mutate: changeColor } = useUpdateNoteColor();
  const { pinned, toggle: togglePinned } = useAlwaysOnTop(note.id);
  const { revealing, onRevealEnd } = useReveal();

  // Save pending text first so the trashed note keeps its latest content, and
  // never delete if that save failed.
  const deleteNow = async () => {
    setConfirmingDelete(false);
    if (await flush()) deletion.mutate(note.id);
  };

  return (
    <NoteWindowFrame
      color={note.color}
      revealing={revealing}
      onRevealEnd={onRevealEnd}
      toolbarStart={
        <ColorPicker
          value={note.color}
          onChange={(color) => changeColor({ id: note.id, color })}
        />
      }
      toolbarEnd={
        <div className="flex items-center gap-0.5">
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label="Keep on top"
            aria-pressed={pinned}
            title={
              pinned ? "Stop keeping on top" : "Keep on top of other windows"
            }
            className="text-current hover:bg-current/15 hover:text-current"
            onClick={togglePinned}
          >
            <Pin className={pinned ? "fill-current" : undefined} />
          </Button>
          {!isEmpty ? (
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label="Delete note"
              title="Delete note"
              className="text-current hover:bg-current/15 hover:text-current"
              onClick={() => setConfirmingDelete(true)}
            >
              <Trash2 />
            </Button>
          ) : null}
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={isEmpty ? "Close and delete empty note" : "Hide note"}
            title={isEmpty ? "Close (an empty note is deleted)" : "Hide note"}
            className="text-current hover:bg-current/15 hover:text-current"
            onClick={() => {
              // An empty note has nothing to keep, so closing it deletes it.
              if (isEmpty) void deleteNow();
              else void hideNote(note.id);
            }}
          >
            <X />
          </Button>
        </div>
      }
      footer={
        <>
          {saveFailed ? (
            <p
              role="alert"
              className="shrink-0 bg-destructive/15 px-3 py-1 text-xs text-destructive"
            >
              Couldn't save. Your text is kept and will be saved on the next
              edit.
            </p>
          ) : null}
          {deletion.isError ? (
            <p
              role="alert"
              className="shrink-0 bg-destructive/15 px-3 py-1 text-xs text-destructive"
            >
              Couldn't delete the note. It is still saved.
            </p>
          ) : null}
          {confirmingDelete ? (
            <ConfirmBar
              message="Delete this note?"
              description="You can restore it for 30 days from Recently Deleted in the tray menu."
              confirmLabel="Delete"
              cancelLabel="Cancel"
              onConfirm={() => void deleteNow()}
              onCancel={() => setConfirmingDelete(false)}
            />
          ) : null}
        </>
      }
    >
      <RichTextEditor
        initialMarkdown={note.content}
        onChange={update}
        onCommit={() => void flush()}
        onLinkClick={(href) =>
          void openExternalLink(href).catch(() => undefined)
        }
        placeholder="Write your note…"
        maxCharacters={NOTE_MAX_CHARS}
        maxBlocks={NOTE_MAX_BLOCKS}
      />
    </NoteWindowFrame>
  );
}
