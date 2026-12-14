import { createFileRoute } from "@tanstack/react-router";

import { NoteWindow, noteParamsSchema, noteQueries } from "@/features/notes";

export const Route = createFileRoute("/notes/$noteId")({
  params: {
    parse: (raw) => noteParamsSchema.parse(raw),
    stringify: ({ noteId }) => ({ noteId }),
  },
  loader: ({ context, params }) =>
    context.queryClient.ensureQueryData(noteQueries.detail(params.noteId)),
  component: NoteRoute,
});

function NoteRoute() {
  const { noteId } = Route.useParams();
  return <NoteWindow noteId={noteId} />;
}
