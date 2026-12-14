import { useSuspenseQuery } from "@tanstack/react-query";

import { X } from "lucide-react";

import { Button } from "@/shared/ui/atoms";
import { ColorPicker, RichTextEditor } from "@/shared/ui/molecules";
import { NoteWindowFrame } from "@/shared/ui/templates";

import { hideNoteWindow, openExternalLink } from "../../api/notesApi";
import { useNoteDraft } from "../../hooks/useNoteDraft";
import { useUpdateNoteColor } from "../../queries/noteMutations";
import { noteQueries } from "../../queries/noteQueries";
import { NOTE_MAX_BLOCKS, NOTE_MAX_CHARS } from "../../schemas/noteLimits";

interface NoteWindowProps {
  noteId: string;
}

/** Note window content bound to the note's data. */
export function NoteWindow({ noteId }: NoteWindowProps) {
  const { data: note } = useSuspenseQuery(noteQueries.detail(noteId));
  const { update, flush, saveFailed } = useNoteDraft(note);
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
      }
      footer={
        saveFailed ? (
          <p
            role="alert"
            className="shrink-0 bg-destructive/15 px-3 py-1 text-xs text-destructive"
          >
            Couldn't save. Your text is kept and will be saved on the next edit.
          </p>
        ) : null
      }
    >
      <RichTextEditor
        initialMarkdown={note.content}
        onChange={update}
        onCommit={flush}
        onLinkClick={(href) => void openExternalLink(href).catch(() => undefined)}
        placeholder="Write your note…"
        maxCharacters={NOTE_MAX_CHARS}
        maxBlocks={NOTE_MAX_BLOCKS}
      />
    </NoteWindowFrame>
  );
}
