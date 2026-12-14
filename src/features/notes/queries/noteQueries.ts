import { queryOptions } from "@tanstack/react-query";

import { getAlwaysOnTop, getNote, listNotes } from "../api/notesApi";

export const noteKeys = {
  all: ["notes"] as const,
  list: (query: string) => ["note-list", query] as const,
  detail: (id: string) => [...noteKeys.all, id] as const,
  alwaysOnTop: (id: string) => [...noteKeys.all, id, "alwaysOnTop"] as const,
};

export const noteQueries = {
  list: (query: string) =>
    queryOptions({
      queryKey: noteKeys.list(query),
      queryFn: () => listNotes(query),
    }),
  alwaysOnTop: (id: string) =>
    queryOptions({
      queryKey: noteKeys.alwaysOnTop(id),
      queryFn: () => getAlwaysOnTop(id),
      staleTime: Infinity,
    }),
  detail: (id: string) =>
    queryOptions({
      queryKey: noteKeys.detail(id),
      queryFn: () => getNote(id),
      // Each window owns its note; nothing else changes it, so never refetch.
      staleTime: Infinity,
    }),
};
