import { Eye, List, Settings, Trash2 } from "lucide-react";

import { AppSidebar, type SidebarEntry } from "@/shared/ui/organisms";

type Page = "notes" | "trash" | "settings";

const ENTRIES: readonly SidebarEntry<Page>[] = [
  { value: "notes", label: "All Notes", icon: <List /> },
  { value: "trash", label: "Recently Deleted", icon: <Trash2 /> },
  { value: "settings", label: "Settings", icon: <Settings /> },
];

/** The main window with a hidden note and its "Show" button pointed out. */
export function RestoreIllustration() {
  return (
    <div
      inert
      className="flex h-44 w-[22rem] overflow-hidden rounded-xl bg-background text-foreground"
    >
      <AppSidebar entries={ENTRIES} current="notes" onSelect={() => {}} />
      <div className="flex flex-1 flex-col items-start gap-2 p-3 text-xs">
        <span className="text-sm font-semibold">All Notes</span>
        <span>Call the dentist</span>
        <span className="rounded-md bg-muted px-1.5 py-0.5">Hidden</span>
        <span className="flex items-center gap-1.5 rounded-lg bg-note-yellow px-2.5 py-1.5 font-medium text-note-ink ring-2 ring-note-ink">
          <Eye className="size-3.5" /> Show
        </span>
      </div>
    </div>
  );
}
