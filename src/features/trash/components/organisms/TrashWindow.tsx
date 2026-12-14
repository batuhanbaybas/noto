import { useEffect, useState } from "react";
import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { ThemeToggle } from "@/features/settings";
import { Button } from "@/shared/ui/atoms";
import { ConfirmBar, SearchField } from "@/shared/ui/molecules";
import { ListWindowLayout } from "@/shared/ui/templates";

import { useDebouncedValue } from "@/shared/hooks/useDebouncedValue";
import { useTrashSync } from "../../hooks/useTrashSync";
import {
  useEmptyTrash,
  usePurgeNote,
  useRestoreNote,
} from "../../queries/trashMutations";
import { trashQueries } from "../../queries/trashQueries";
import type { DeletedNote } from "../../schemas/deletedNoteSchema";
import { DeletedNoteRow } from "./DeletedNoteRow";

const SEARCH_DEBOUNCE_MS = 250;

type Pending = { kind: "purge"; note: DeletedNote } | { kind: "empty" } | null;

interface TrashWindowProps {
  /** Search text from the route; the source of truth for the list. */
  query: string;
  onQueryChange: (query: string) => void;
}

/** "Recently Deleted": search, restore, and permanently delete notes. */
export function TrashWindow({ query, onQueryChange }: TrashWindowProps) {
  useTrashSync();
  const [input, setInput] = useState(query);
  const debounced = useDebouncedValue(input, SEARCH_DEBOUNCE_MS);
  const [pending, setPending] = useState<Pending>(null);

  useEffect(() => {
    if (debounced !== query) onQueryChange(debounced);
  }, [debounced, query, onQueryChange]);

  const { data: notes = [], isError } = useQuery({
    ...trashQueries.list(query),
    placeholderData: keepPreviousData,
  });
  const restore = useRestoreNote();
  const purge = usePurgeNote();
  const empty = useEmptyTrash();
  const failed = restore.isError || purge.isError || empty.isError;
  const searching = query.trim() !== "";

  return (
    <ListWindowLayout
      headerActions={<ThemeToggle />}
      title="Recently Deleted"
      current="trash"
      toolbar={
        <SearchField
          label="Search deleted notes"
          placeholder="Search deleted notes"
          value={input}
          onChange={setInput}
        />
      }
      footer={
        <>
          {failed || isError ? (
            <p
              role="alert"
              className="shrink-0 bg-destructive/15 px-4 py-1.5 text-xs text-destructive"
            >
              Something went wrong. Your notes were not changed.
            </p>
          ) : null}
          {pending ? (
            <ConfirmBar
              message={
                pending.kind === "purge"
                  ? "Delete this note forever?"
                  : `Delete ${notes.length === 1 ? "this note" : "all deleted notes"} forever?`
              }
              description="This can't be undone."
              confirmLabel="Delete forever"
              cancelLabel="Cancel"
              onCancel={() => setPending(null)}
              onConfirm={() => {
                if (pending.kind === "purge") purge.mutate(pending.note.id);
                else empty.mutate();
                setPending(null);
              }}
            />
          ) : (
            <footer className="flex shrink-0 items-center justify-between border-t px-4 py-2 text-xs text-muted-foreground">
              <span>
                {notes.length === 1 ? "1 note" : `${notes.length} notes`}
              </span>
              <Button
                variant="ghost"
                size="sm"
                className="text-destructive hover:text-destructive"
                disabled={notes.length === 0 || searching}
                title={
                  searching ? "Clear the search to empty everything" : undefined
                }
                onClick={() => setPending({ kind: "empty" })}
              >
                Empty Recently Deleted
              </Button>
            </footer>
          )}
        </>
      }
    >
      {notes.length === 0 ? (
        <p className="px-4 py-12 text-center text-sm text-muted-foreground motion-safe:animate-in motion-safe:fade-in">
          {searching
            ? "No deleted notes match your search."
            : "No deleted notes."}
        </p>
      ) : (
        <ul>
          {notes.map((note, index) => (
            <DeletedNoteRow
              index={index}
              key={note.id}
              note={note}
              onRestore={(target) => restore.mutate(target.id)}
              onDeleteForever={(target) =>
                setPending({ kind: "purge", note: target })
              }
            />
          ))}
        </ul>
      )}
    </ListWindowLayout>
  );
}
