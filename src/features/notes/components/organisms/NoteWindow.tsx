import { useSuspenseQuery } from "@tanstack/react-query";
import { useState } from "react";

import { MarkdownEditor } from "@/shared/ui/molecules";
import { NoteWindowFrame } from "@/shared/ui/templates";

import { openExternalLink } from "../../api/notesApi";
import { useNoteDraft } from "../../hooks/useNoteDraft";
import { noteQueries } from "../../queries/noteQueries";
import {
  NOTE_MAX_CHARS,
  NOTE_MAX_LINES,
  fitsNoteLimits,
  noteLength,
} from "../../schemas/noteLimits";

interface NoteWindowProps {
  noteId: string;
}

/** Note window content bound to the note's data. */
export function NoteWindow({ noteId }: NoteWindowProps) {
  const { data: note } = useSuspenseQuery(noteQueries.detail(noteId));
  const { draft, update, flush, saveFailed } = useNoteDraft(note);
  const [rejected, setRejected] = useState(false);
  const length = noteLength(draft);

  return (
    <NoteWindowFrame
      color={note.color}
      footer={
        <>
          {saveFailed ? (
            <p role="alert" className="shrink-0 bg-destructive/15 px-3 py-1 text-xs text-destructive">
              Couldn't save. Your text is kept and will be saved on the next edit.
            </p>
          ) : null}
          <p
            role={rejected ? "alert" : undefined}
            className={`shrink-0 px-3 pb-1.5 text-right text-xs ${rejected ? "font-medium text-destructive" : "opacity-50"}`}
          >
            {rejected
              ? `Note is full (${NOTE_MAX_CHARS} characters, ${NOTE_MAX_LINES} lines)`
              : `${length}/${NOTE_MAX_CHARS}`}
          </p>
        </>
      }
    >
      <MarkdownEditor
        value={draft}
        onChange={(next) => {
          setRejected(false);
          update(next);
        }}
        canAccept={fitsNoteLimits}
        onReject={() => setRejected(true)}
        onCommit={flush}
        onLinkClick={(href) => void openExternalLink(href).catch(() => undefined)}
        placeholder="Write your note in markdown…"
      />
    </NoteWindowFrame>
  );
}
