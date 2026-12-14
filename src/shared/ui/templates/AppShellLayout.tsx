import type { ReactNode } from "react";

interface AppShellLayoutProps {
  sidebar: ReactNode;
  /** Key of the current page; a change replays the short page fade. */
  pageKey: string;
  children: ReactNode;
}

/**
 * Frame of the main window: a fixed sidebar and the current page next to it.
 * It paints the window background because pages are transparent (index.css).
 */
export function AppShellLayout({
  sidebar,
  pageKey,
  children,
}: AppShellLayoutProps) {
  return (
    <div className="flex h-screen w-screen cursor-default bg-background text-foreground transition-colors duration-300">
      {sidebar}
      <div
        key={pageKey}
        className="min-w-0 flex-1 motion-safe:animate-in motion-safe:duration-150 motion-safe:fade-in"
      >
        {children}
      </div>
    </div>
  );
}
