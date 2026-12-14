import { List, Settings, Trash2 } from "lucide-react";

import type { AppWindow } from "@/shared/lib/appWindows";
import { openAppWindow } from "@/shared/lib/windowApi";

import { SegmentedControl, type SegmentedOption } from "../molecules";

const OPTIONS: readonly SegmentedOption<AppWindow>[] = [
  { value: "notes", label: "All notes", icon: <List /> },
  { value: "trash", label: "Recently deleted", icon: <Trash2 /> },
  { value: "settings", label: "Settings", icon: <Settings /> },
];

interface WindowSwitcherProps {
  current: AppWindow;
}

/**
 * Small icon switch in a window's title area to jump to the other app windows.
 * Each one is its own native window, so this opens it (or focuses it) rather
 * than navigating inside the current one.
 */
export function WindowSwitcher({ current }: WindowSwitcherProps) {
  return (
    <SegmentedControl
      label="Windows"
      value={current}
      options={OPTIONS}
      onChange={(next) => {
        if (next !== current) void openAppWindow(next).catch(() => undefined);
      }}
    />
  );
}
