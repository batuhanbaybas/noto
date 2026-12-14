import { useState } from "react";
import { useSuspenseQuery } from "@tanstack/react-query";
import {
  ArrowDownLeft,
  ArrowDownRight,
  ArrowUpLeft,
  ArrowUpRight,
} from "lucide-react";

import {
  MAX_OPACITY,
  MIN_OPACITY,
  QUICK_ACTIONS,
  fabQueries,
  quickActionInfo,
  useFabStatusSync,
  useRevealFab,
  useSetFabEnabled,
  useUpdateFabSettings,
  type Corner,
  type FabSettings,
  type QuickAction,
} from "@/features/fab";
import { markDragHintSeen, wasDragHintSeen } from "../../storage/hintStorage";
import { useReorderDrag } from "@/shared/hooks/useReorderDrag";
import { Button, Checkbox } from "@/shared/ui/atoms";
import {
  ColorPicker,
  InfoNote,
  SegmentedControl,
  SliderField,
  ToggleRow,
  type SegmentedOption,
} from "@/shared/ui/molecules";

const CORNERS: readonly SegmentedOption<Corner>[] = [
  { value: "top_left", label: "Top left", icon: <ArrowUpLeft /> },
  { value: "top_right", label: "Top right", icon: <ArrowUpRight /> },
  { value: "bottom_left", label: "Bottom left", icon: <ArrowDownLeft /> },
  { value: "bottom_right", label: "Bottom right", icon: <ArrowDownRight /> },
];

function Section({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) {
  return (
    <section className="space-y-3 border-b px-4 py-4">
      <h2 className="text-sm font-semibold">{title}</h2>
      {children}
    </section>
  );
}

/** Moves `item` one place within `list`; returns the list unchanged at an end. */
function moved<T>(list: readonly T[], item: T, by: -1 | 1): T[] {
  const from = list.indexOf(item);
  const to = from + by;
  if (from < 0 || to < 0 || to >= list.length) return [...list];
  const next = [...list];
  next.splice(from, 1);
  next.splice(to, 0, item);
  return next;
}

/** Everything the user can change about the floating button. */
export function FabSettingsSection() {
  const { data: settings } = useSuspenseQuery(fabQueries.settings());
  const { data: status } = useSuspenseQuery(fabQueries.status());
  useFabStatusSync();
  const setEnabled = useSetFabEnabled();
  const reveal = useRevealFab();
  const update = useUpdateFabSettings();
  const save = (patch: Partial<FabSettings>) =>
    update.mutate({ ...settings, ...patch });

  // The "grab here" animation plays once, ever, on the first item.
  const [hintPending, setHintPending] = useState(() => !wasDragHintSeen());
  const endHint = () => {
    markDragHintSeen();
    setHintPending(false);
  };
  const drag = useReorderDrag(settings.actions, (actions) => {
    endHint();
    save({ actions });
  });

  // Switched-on actions in fan order (live while dragging), then the others.
  const off = QUICK_ACTIONS.map((info) => info.action).filter(
    (action) => !settings.actions.includes(action),
  );
  const enabled = drag.order;
  const rows: QuickAction[] = [...enabled, ...off];
  const toggle = (action: QuickAction, on: boolean) =>
    save({
      actions: on
        ? [...settings.actions, action]
        : settings.actions.filter((entry) => entry !== action),
    });

  return (
    <div>
      <Section title="Floating button">
        <label className="flex cursor-pointer items-center gap-3 text-sm">
          <Checkbox
            checked={status.enabled}
            disabled={setEnabled.isPending}
            onChange={(event) => setEnabled.mutate(event.target.checked)}
          />
          Show the floating button
        </label>
        {status.hidden ? (
          <div className="flex items-center justify-between gap-3 rounded-md bg-muted px-3 py-2 text-sm">
            <span>Hidden for a moment. It comes back by itself.</span>
            <Button
              size="xs"
              disabled={reveal.isPending}
              onClick={() => reveal.mutate()}
            >
              Show now
            </Button>
          </div>
        ) : (
          <InfoNote>
            Is the button covering something? Right-click it to hide it for a
            minute; it comes back by itself.
          </InfoNote>
        )}
      </Section>
      <Section title="Corner">
        <SegmentedControl
          label="Corner"
          value={settings.corner}
          options={CORNERS}
          onChange={(corner) => save({ corner })}
        />
      </Section>

      <Section title="Color">
        <div className="flex items-center gap-3">
          <Button
            size="xs"
            variant={settings.color === null ? "default" : "outline"}
            onClick={() => save({ color: null })}
          >
            Match theme
          </Button>
          <ColorPicker
            value={settings.color}
            onChange={(color) => save({ color })}
          />
        </div>
      </Section>

      <Section title="Opacity">
        <SliderField
          label="When idle"
          value={settings.idleOpacity}
          min={MIN_OPACITY}
          max={MAX_OPACITY}
          unit="%"
          onCommit={(idleOpacity) => save({ idleOpacity })}
        />
        <SliderField
          label="When hovered"
          value={settings.hoverOpacity}
          min={MIN_OPACITY}
          max={MAX_OPACITY}
          unit="%"
          onCommit={(hoverOpacity) => save({ hoverOpacity })}
        />
      </Section>

      <section className="pt-4">
        <h2 className="px-4 pb-2 text-sm font-semibold">Menu items</h2>
        <div className="px-4 pb-3">
          {settings.actions.length === 0 ? (
            <InfoNote variant="notice">
              No items selected. Clicking the button will create a new note
              directly, without opening the menu.
            </InfoNote>
          ) : (
            <InfoNote>
              Drag an item by its handle (the grip on the left) to change the
              order. Turn every item off and the button creates a new note with
              one click.
            </InfoNote>
          )}
        </div>
        <ul className="border-t">
          {rows.map((action) => {
            const { label, Icon } = quickActionInfo(action);
            const on = enabled.includes(action);
            const index = enabled.indexOf(action);
            return (
              <ToggleRow
                key={action}
                icon={<Icon />}
                label={label}
                checked={on}
                rowRef={drag.rowRef(action)}
                dragging={drag.draggingId === action}
                hint={hintPending && on && index === 0}
                onHintEnd={endHint}
                style={drag.rowStyle(action)}
                onHandlePointerDown={
                  on ? drag.handleProps(action).onPointerDown : undefined
                }
                onToggle={(checked) => toggle(action, checked)}
                onMoveUp={
                  on && index > 0
                    ? () =>
                        save({ actions: moved(settings.actions, action, -1) })
                    : undefined
                }
                onMoveDown={
                  on && index < enabled.length - 1
                    ? () =>
                        save({ actions: moved(settings.actions, action, 1) })
                    : undefined
                }
              />
            );
          })}
        </ul>
      </section>

      {update.error ? (
        <p role="alert" className="px-4 py-3 text-sm text-destructive">
          {update.error.message}
        </p>
      ) : null}
    </div>
  );
}
