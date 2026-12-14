import type { ReactNode } from "react";

import { cn } from "@/shared/lib/utils";

interface SidebarItemProps {
  label: string;
  icon: ReactNode;
  active: boolean;
  onSelect: () => void;
}

/** One row of a sidebar source list: icon and label, highlighted when current. */
export function SidebarItem({
  label,
  icon,
  active,
  onSelect,
}: SidebarItemProps) {
  return (
    <button
      type="button"
      aria-current={active ? "page" : undefined}
      onClick={onSelect}
      className={cn(
        "flex w-full cursor-default items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-sm outline-none transition-colors duration-150 focus-visible:ring-2 focus-visible:ring-ring/60 [&_svg]:size-4 [&_svg]:shrink-0",
        active
          ? "bg-foreground/10 font-medium text-foreground"
          : "text-muted-foreground hover:bg-foreground/5 hover:text-foreground",
      )}
    >
      {icon}
      <span className="truncate">{label}</span>
    </button>
  );
}
