import { useSuspenseQuery } from "@tanstack/react-query";
import { Plus } from "lucide-react";
import type { CSSProperties } from "react";

import { useTheme } from "@/features/settings";
import { NOTE_TEXT } from "@/shared/lib/noteColorClasses";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms";
import { RadialMenu, type RadialMenuItem } from "@/shared/ui/molecules";

import { useFab } from "../../hooks/useFab";
import { useFabSettingsSync } from "../../hooks/useFabSettingsSync";
import { useFabTip } from "../../hooks/useFabTip";
import { ANCHOR, EXPANDED_SIZE, FAN_RADIUS } from "../../lib/fabLayout";
import { quickActionInfo } from "../../lib/quickActions";
import { fabQueries } from "../../queries/fabQueries";
import { quickActionSchema } from "../../schemas/fabSchema";

/**
 * The floating "+" button. Click it to fan out the actions the user chose. It
 * sits in the corner picked in Settings, and its window is tiny while closed
 * so it never covers the apps underneath.
 */
export function FloatingActionButton() {
  useTheme();
  useFabSettingsSync();
  const { data: settings } = useSuspenseQuery(fabQueries.settings());
  const { expanded, open, direction, failed, toggle, run, hide } = useFab();
  const { showTip, hideTip } = useFabTip(expanded);

  const items: RadialMenuItem[] = settings.actions.map((action) => {
    const { label, Icon } = quickActionInfo(action);
    return { id: action, label, icon: <Icon /> };
  });

  // Centre of the button inside the window. The window grows away from it.
  const far = EXPANDED_SIZE - ANCHOR;
  const centre = expanded
    ? {
        x: direction.dx > 0 ? ANCHOR : far,
        y: direction.dy > 0 ? ANCHOR : far,
      }
    : { x: ANCHOR, y: ANCHOR };

  // No items chosen: the button is a one-click "new note".
  const direct = settings.actions.length === 0;

  const look = {
    "--fab-idle": settings.idleOpacity / 100,
    "--fab-hover": settings.hoverOpacity / 100,
  } as CSSProperties;

  return (
    <div
      style={look}
      className={cn(
        "relative h-screen w-screen select-none transition-opacity duration-200 hover:opacity-(--fab-hover)",
        expanded ? "opacity-100" : "opacity-(--fab-idle)",
      )}
    >
      <div className="absolute" style={{ left: centre.x, top: centre.y }}>
        <RadialMenu
          items={items}
          open={open}
          direction={direction}
          radius={FAN_RADIUS}
          onSelect={(id) => {
            const parsed = quickActionSchema.safeParse(id);
            if (parsed.success) void run(parsed.data);
          }}
        />
        <Button
          aria-label={
            direct
              ? "New note"
              : open
                ? "Close quick actions"
                : "Open quick actions"
          }
          aria-expanded={direct ? undefined : open}
          onPointerEnter={showTip}
          onPointerLeave={hideTip}
          onContextMenu={(event) => {
            event.preventDefault();
            hideTip();
            void hide();
          }}
          onClick={
            direct
              ? () => {
                  hideTip();
                  void run("new_note");
                }
              : toggle
          }
          style={
            settings.color
              ? { backgroundColor: `var(--note-${settings.color})` }
              : undefined
          }
          className={cn(
            "absolute -top-6 -left-6 size-12 cursor-pointer rounded-full shadow-xl",
            settings.color && NOTE_TEXT[settings.color],
            failed && "ring-2 ring-destructive",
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
