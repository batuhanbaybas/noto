import { useMutation, useQueryClient } from "@tanstack/react-query";

import type { NoteColor } from "@/shared/lib/noteColors";

import { deleteNote, setNoteColor, updateNoteContent } from "../api/notesApi";
import type { Note } from "../schemas/noteSchema";
import { noteKeys } from "./noteQueries";

interface UpdateNoteContentVariables {
  id: string;
  content: string;
}

export function useUpdateNoteContent() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, content }: UpdateNoteContentVariables) =>
      updateNoteContent(id, content),
    onSuccess: (_result, { id, content }) => {
      // Keep the cache in step with SQLite without a refetch.
      queryClient.setQueryData<Note>(noteKeys.detail(id), (old) =>
        old ? { ...old, content, updatedAt: Date.now() } : old,
      );
    },
  });
}

interface UpdateNoteColorVariables {
  id: string;
  color: NoteColor;
}

export function useUpdateNoteColor() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, color }: UpdateNoteColorVariables) =>
      setNoteColor(id, color),
    onSuccess: (_result, { id, color }) => {
      queryClient.setQueryData<Note>(noteKeys.detail(id), (old) =>
        old ? { ...old, color, updatedAt: Date.now() } : old,
      );
    },
  });
}

export function useDeleteNote() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => deleteNote(id),
    onSuccess: (_result, id) => {
      queryClient.removeQueries({ queryKey: noteKeys.detail(id) });
    },
  });
}
