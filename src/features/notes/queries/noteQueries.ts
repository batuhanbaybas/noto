import { queryOptions } from "@tanstack/react-query";

import { getNote } from "../api/notesApi";

export const noteKeys = {
  all: ["notes"] as const,
  detail: (id: string) => [...noteKeys.all, id] as const,
};

export const noteQueries = {
  detail: (id: string) =>
    queryOptions({
      queryKey: noteKeys.detail(id),
      queryFn: () => getNote(id),
      // Each window owns its note; nothing else changes it, so never refetch.
      staleTime: Infinity,
    }),
};
