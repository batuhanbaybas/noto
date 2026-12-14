import { useSuspenseQuery } from "@tanstack/react-query";

import { RichTextEditor } from "@/shared/ui/molecules";
import { NoteWindowFrame } from "@/shared/ui/templates";

import { openExternalLink } from "../../api/notesApi";
import { useNoteDraft } from "../../hooks/useNoteDraft";
import { noteQueries } from "../../queries/noteQueries";
import { NOTE_MAX_BLOCKS, NOTE_MAX_CHARS } from "../../schemas/noteLimits";

interface NoteWindowProps {
  noteId: string;
}

/** Note window content bound to the note's data. */
export function NoteWindow({ noteId }: NoteWindowProps) {
  const { data: note } = useSuspenseQuery(noteQueries.detail(noteId));
  const { update, flush, saveFailed } = useNoteDraft(note);

  return (
    <NoteWindowFrame
      color={note.color}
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
