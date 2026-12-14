import { useSuspenseQuery } from "@tanstack/react-query";

import { useState } from "react";
import { Trash2, X } from "lucide-react";

import { Button } from "@/shared/ui/atoms";
import { ColorPicker, ConfirmBar, RichTextEditor } from "@/shared/ui/molecules";
import { NoteWindowFrame } from "@/shared/ui/templates";

import { hideNoteWindow, openExternalLink } from "../../api/notesApi";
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

  return (
    <NoteWindowFrame
      color={note.color}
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
            aria-label="Delete note"
            title="Delete note"
            className="text-current hover:bg-current/15 hover:text-current"
            onClick={() => {
              // Nothing to lose in an empty note, so skip the confirmation.
              if (isEmpty()) deletion.mutate(note.id);
              else setConfirmingDelete(true);
            }}
          >
            <Trash2 />
          </Button>
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label="Hide note"
            title="Hide note"
            className="text-current hover:bg-current/15 hover:text-current"
            onClick={() => void hideNoteWindow()}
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
              confirmLabel="Delete"
              cancelLabel="Cancel"
              onConfirm={() => {
                setConfirmingDelete(false);
                deletion.mutate(note.id);
              }}
              onCancel={() => setConfirmingDelete(false)}
            />
          ) : null}
        </>
      }
    >
      <RichTextEditor
        initialMarkdown={note.content}
        onChange={update}
        onCommit={flush}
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
