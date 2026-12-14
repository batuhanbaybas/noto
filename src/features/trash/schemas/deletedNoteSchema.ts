import { z } from "zod";

import { NOTE_COLORS } from "@/shared/lib/noteColors";

export const deletedNoteSchema = z.object({
  id: z.string().regex(/^[0-9a-f]{32}$/),
  title: z.string(),
  preview: z.string(),
  color: z.enum(NOTE_COLORS),
  deletedAt: z.number().int(),
  expiresAt: z.number().int(),
});

export type DeletedNote = z.infer<typeof deletedNoteSchema>;

export const deletedNotesSchema = z.array(deletedNoteSchema);
