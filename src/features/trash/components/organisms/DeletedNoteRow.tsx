import { RotateCcw, Trash2 } from "lucide-react";

import { daysUntil, timeAgo } from "@/shared/lib/relativeTime";
import { Button, ColorDot } from "@/shared/ui/atoms";

import type { DeletedNote } from "../../schemas/deletedNoteSchema";

interface DeletedNoteRowProps {
  note: DeletedNote;
  onRestore: (note: DeletedNote) => void;
  onDeleteForever: (note: DeletedNote) => void;
}

export function DeletedNoteRow({
  note,
  onRestore,
  onDeleteForever,
}: DeletedNoteRowProps) {
  const daysLeft = daysUntil(note.expiresAt);

  return (
    <li className="flex items-center gap-3 border-b px-4 py-3 hover:bg-accent/50">
      <ColorDot color={note.color} className="size-4" />
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">{note.title}</p>
        {note.preview ? (
          <p className="truncate text-xs text-muted-foreground">
            {note.preview}
          </p>
        ) : null}
        <p className="text-xs text-muted-foreground/80">
          Deleted {timeAgo(note.deletedAt)} ·{" "}
          {daysLeft === 1 ? "1 day left" : `${daysLeft} days left`}
        </p>
      </div>
      <div className="flex shrink-0 gap-1">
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
      </div>
    </li>
  );
}
