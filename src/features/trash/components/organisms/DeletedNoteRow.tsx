import { RotateCcw, Trash2 } from "lucide-react";

import { daysUntil, timeAgo } from "@/shared/lib/relativeTime";
import { Button } from "@/shared/ui/atoms";
import { ListRow } from "@/shared/ui/molecules";

import type { DeletedNote } from "../../schemas/deletedNoteSchema";

interface DeletedNoteRowProps {
  note: DeletedNote;
  index: number;
  onRestore: (note: DeletedNote) => void;
  onDeleteForever: (note: DeletedNote) => void;
}

export function DeletedNoteRow({
  note,
  index,
  onRestore,
  onDeleteForever,
}: DeletedNoteRowProps) {
  const daysLeft = daysUntil(note.expiresAt);

  return (
    <ListRow
      index={index}
      color={note.color}
      title={note.title}
      preview={note.preview}
      meta={`Deleted ${timeAgo(note.deletedAt)} · ${daysLeft === 1 ? "1 day left" : `${daysLeft} days left`}`}
      actions={
        <>
          <Button
            variant="outline"
            size="sm"
            aria-label={`Restore ${note.title}`}
            onClick={() => onRestore(note)}
          >
            <RotateCcw /> Restore
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={`Delete ${note.title} forever`}
            title="Delete forever"
            className="text-destructive hover:text-destructive"
            onClick={() => onDeleteForever(note)}
          >
            <Trash2 />
          </Button>
        </>
      }
    />
  );
}
