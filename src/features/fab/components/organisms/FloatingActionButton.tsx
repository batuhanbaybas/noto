import {
  Eye,
  FilePlus,
  Keyboard,
  List,
  Plus,
  Trash2,
  type LucideIcon,
} from "lucide-react";

import { useTheme } from "@/features/settings";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms";
import { RadialMenu, type RadialMenuItem } from "@/shared/ui/molecules";

import { startFabDrag } from "../../api/fabApi";
import { useDragOrClick } from "../../hooks/useDragOrClick";
import { useFab } from "../../hooks/useFab";
import { ANCHOR, EXPANDED_SIZE, FAN_RADIUS } from "../../lib/fabLayout";
import { quickActionSchema, type QuickAction } from "../../schemas/fabSchema";

const ACTIONS: readonly {
  action: QuickAction;
  label: string;
  Icon: LucideIcon;
}[] = [
  { action: "new_note", label: "New note", Icon: FilePlus },
  { action: "all_notes", label: "All notes", Icon: List },
  { action: "toggle_notes", label: "Show / hide notes", Icon: Eye },
  { action: "recently_deleted", label: "Recently deleted", Icon: Trash2 },
  { action: "shortcuts", label: "Keyboard shortcuts", Icon: Keyboard },
];

const ITEMS: readonly RadialMenuItem[] = ACTIONS.map(
  ({ action, label, Icon }) => ({ id: action, label, icon: <Icon /> }),
);

/**
 * The floating "+" button. Click it to fan out the main actions; drag it to
 * move it anywhere on any screen. Its window is tiny while closed so it never
 * covers the apps underneath.
 */
export function FloatingActionButton() {
  useTheme();
  const { expanded, open, direction, failed, toggle, run } = useFab();
  const drag = useDragOrClick(() => void startFabDrag(), !expanded);

  // Centre of the button inside the window. The window grows away from it.
  const far = EXPANDED_SIZE - ANCHOR;
  const centre = expanded
    ? {
        x: direction.dx > 0 ? ANCHOR : far,
        y: direction.dy > 0 ? ANCHOR : far,
      }
    : { x: ANCHOR, y: ANCHOR };

  return (
    <div
      className={cn(
        "relative h-screen w-screen select-none transition-opacity duration-200 hover:opacity-100",
        expanded ? "opacity-100" : "opacity-40",
      )}
    >
      <div className="absolute" style={{ left: centre.x, top: centre.y }}>
        <RadialMenu
          items={ITEMS}
          open={open}
          direction={direction}
          radius={FAN_RADIUS}
          onSelect={(id) => {
            const parsed = quickActionSchema.safeParse(id);
            if (parsed.success) void run(parsed.data);
          }}
        />
        <Button
          aria-label={open ? "Close quick actions" : "Open quick actions"}
          aria-expanded={open}
          title={failed ? "Something went wrong" : "Quick actions"}
          onPointerDown={drag.onPointerDown}
          onPointerMove={drag.onPointerMove}
          onClick={drag.guardClick(toggle)}
          className={cn(
            "absolute -top-6 -left-6 size-12 rounded-full shadow-xl",
            expanded ? "cursor-pointer" : "cursor-grab",
          )}
        >
          <Plus
            className={cn(
              "size-6 transition-transform duration-200",
              open && "rotate-45",
            )}
          />
        </Button>
      </div>
    </div>
  );
}
