import type { ReactNode } from "react";

interface ListWindowLayoutProps {
  title: string;
  /** Small controls on the right of the title, e.g. the theme switch. */
  headerActions?: ReactNode;
  /** Controls under the title, e.g. a search field. */
  toolbar?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
}

/**
 * Layout of a regular (non-note) window: title and toolbar on top, a scrolling
 * list, and a footer. It sits inside the app shell, which paints the background.
 */
export function ListWindowLayout({
  title,
  headerActions,
  toolbar,
  children,
  footer,
}: ListWindowLayoutProps) {
  return (
    <div className="flex h-full w-full flex-col">
      <header className="shrink-0 space-y-3 border-b px-4 pt-4 pb-3">
        <div className="flex items-center justify-between gap-3">
          <h1 className="text-lg font-semibold">{title}</h1>
          {headerActions}
        </div>
        {toolbar}
      </header>
      <main className="min-h-0 flex-1 overflow-auto">{children}</main>
      {footer}
    </div>
  );
}
