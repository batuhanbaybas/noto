import type { ReactNode } from "react";

import { Logo } from "../atoms";
import { SidebarItem } from "../molecules";

export interface SidebarEntry<T extends string> {
  value: T;
  label: string;
  icon: ReactNode;
}

interface AppSidebarProps<T extends string> {
  entries: readonly SidebarEntry<T>[];
  current: T | null;
  onSelect: (value: T) => void;
  /** Quiet line pinned to the bottom, e.g. the app version. */
  footer?: ReactNode;
}

/**
 * Source list on the left of the main window, like the sidebar of a native
 * notes or settings app. Purely presentational: the router decides `current`.
 */
export function AppSidebar<T extends string>({
  entries,
  current,
  onSelect,
  footer,
}: AppSidebarProps<T>) {
  return (
    <nav
      aria-label="Sections"
      className="flex w-48 shrink-0 select-none flex-col gap-0.5 border-r bg-muted/50 p-2 pt-3"
    >
      <p className="flex items-center gap-1.5 px-2 pb-3 text-sm font-semibold">
        <Logo />
        noto
      </p>
      {entries.map((entry) => (
        <SidebarItem
          key={entry.value}
          label={entry.label}
          icon={entry.icon}
          active={entry.value === current}
          onSelect={() => onSelect(entry.value)}
        />
      ))}
      {footer ? (
        <p className="mt-auto px-2 pb-1 text-xs text-muted-foreground">
          {footer}
        </p>
      ) : null}
    </nav>
  );
}
