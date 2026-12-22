import type { Platform } from "../schemas/platformSchema";

export type StepId = "tray" | "create" | "write" | "dismiss" | "restore";

export interface Step {
  id: StepId;
  title: string;
  description: string;
}

const TRAY: Record<Platform, Omit<Step, "id">> = {
  macos: {
    title: "noto lives up here",
    description:
      "There is no big window to open. Click the n in your menu bar to see everything noto can do.",
  },
  windows: {
    title: "noto lives down here",
    description:
      "There is no big window to open. Click the n to see the menu. Can’t see it? Look under ^.",
  },
  linux: {
    title: "noto lives in your system tray",
    description:
      "There is no big window to open. Click the n to see the menu. On GNOME you may need the AppIndicator extension.",
  },
};

export function tutorialSteps(platform: Platform): readonly Step[] {
  return [
    { id: "tray", ...TRAY[platform] },
    {
      id: "create",
      title: "Create a note",
      description:
        "Click the n button in the bottom right corner of your screen, then choose New note. You can also pick New Note from the n menu.",
    },
    {
      id: "write",
      title: "Just start typing",
      description:
        "Your note saves as you write. Drag it by the top bar. Hover over it to change the color or pin it above other apps.",
    },
    {
      id: "dismiss",
      title: "Done with a note?",
      description:
        "The × only hides it, your note is safe. The trash icon deletes it.",
    },
    {
      id: "restore",
      title: "Get a note back",
      description:
        "Open All Notes and press Show to bring a hidden note back. Deleted one by mistake? It waits in Recently Deleted for 30 days.",
    },
  ];
}
