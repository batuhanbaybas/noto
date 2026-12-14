import { queryOptions } from "@tanstack/react-query";

import { listDeletedNotes } from "../api/trashApi";

export const trashKeys = {
  all: ["trash"] as const,
  list: (query: string) => [...trashKeys.all, "list", query] as const,
};

export const trashQueries = {
  list: (query: string) =>
    queryOptions({
      queryKey: trashKeys.list(query),
      queryFn: () => listDeletedNotes(query),
    }),
};
