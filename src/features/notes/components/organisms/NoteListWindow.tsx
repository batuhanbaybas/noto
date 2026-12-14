import { useEffect, useState } from "react";
import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { Eye, EyeOff, Trash2 } from "lucide-react";

import { ThemeToggle } from "@/features/settings";
import { useDebouncedValue } from "@/shared/hooks/useDebouncedValue";
import { timeAgo } from "@/shared/lib/relativeTime";
import { Button } from "@/shared/ui/atoms";
import { ConfirmBar, ListRow, SearchField } from "@/shared/ui/molecules";
import { ListWindowLayout } from "@/shared/ui/templates";

import { useNoteListSync } from "../../hooks/useNoteListSync";
import {
  useDeleteNote,
  useHideNote,
  useShowNote,
} from "../../queries/noteMutations";
import { noteQueries } from "../../queries/noteQueries";
import type { NoteSummary } from "../../schemas/noteSchema";

const SEARCH_DEBOUNCE_MS = 250;

interface NoteListWindowProps {
  /** Search text from the route; the source of truth for the list. */
  query: string;
  onQueryChange: (query: string) => void;
}

/** "All Notes": find a note, bring a hidden one back, or delete one. */
export function NoteListWindow({ query, onQueryChange }: NoteListWindowProps) {
  useNoteListSync();
  const [input, setInput] = useState(query);
  const debounced = useDebouncedValue(input, SEARCH_DEBOUNCE_MS);
  const [pendingDelete, setPendingDelete] = useState<NoteSummary | null>(null);

  useEffect(() => {
    if (debounced !== query) onQueryChange(debounced);
  }, [debounced, query, onQueryChange]);

  const { data: notes = [], isError } = useQuery({
    ...noteQueries.list(query),
    placeholderData: keepPreviousData,
  });
  const show = useShowNote();
  const hide = useHideNote();
  const remove = useDeleteNote();
  const failed = isError || show.isError || hide.isError || remove.isError;
  const searching = query.trim() !== "";

  return (
    <ListWindowLayout
      headerActions={<ThemeToggle />}
      title="All Notes"
      current="notes"
      toolbar={
        <SearchField
          label="Search notes"
          placeholder="Search notes"
          value={input}
          onChange={setInput}
        />
      }
      footer={
        <>
          {failed ? (
            <p
              role="alert"
              className="shrink-0 bg-destructive/15 px-4 py-1.5 text-xs text-destructive"
            >
              Something went wrong. Your notes were not changed.
            </p>
          ) : null}
          {pendingDelete ? (
            <ConfirmBar
              message="Delete this note?"
              description="You can restore it for 30 days from Recently Deleted in the tray menu."
              confirmLabel="Delete"
              cancelLabel="Cancel"
              onCancel={() => setPendingDelete(null)}
              onConfirm={() => {
                remove.mutate(pendingDelete.id);
                setPendingDelete(null);
              }}
            />
          ) : (
            <footer className="shrink-0 border-t px-4 py-2 text-xs text-muted-foreground">
              {notes.length === 1 ? "1 note" : `${notes.length} notes`}
            </footer>
          )}
        </>
      }
    >
      {notes.length === 0 ? (
        <p className="px-4 py-12 text-center text-sm text-muted-foreground motion-safe:animate-in motion-safe:fade-in">
          {searching
            ? "No notes match your search."
            : "No notes yet. Choose New Note in the menu bar."}
        </p>
      ) : (
        <ul>
          {notes.map((note, index) => (
            <ListRow
              key={note.id}
              index={index}
              color={note.color}
              title={note.title}
              preview={note.preview}
              badge={note.visible ? undefined : "Hidden"}
              meta={`Edited ${timeAgo(note.updatedAt)}`}
              actions={
                <>
                  {note.visible ? (
                    <Button
                      variant="outline"
                      size="sm"
                      aria-label={`Hide ${note.title}`}
                      onClick={() => hide.mutate(note.id)}
                    >
                      <EyeOff /> Hide
                    </Button>
                  ) : (
                    <Button
                      variant="outline"
                      size="sm"
                      aria-label={`Show ${note.title}`}
                      onClick={() => show.mutate(note.id)}
                    >
                      <Eye /> Show
                    </Button>
                  )}
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={`Delete ${note.title}`}
                    title="Delete"
                    className="text-destructive hover:text-destructive"
                    onClick={() => setPendingDelete(note)}
                  >
                    <Trash2 />
                  </Button>
                </>
              }
            />
          ))}
        </ul>
      )}
    </ListWindowLayout>
  );
}
