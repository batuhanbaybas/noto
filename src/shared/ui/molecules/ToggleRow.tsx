import type { PointerEvent, ReactNode, Ref } from "react";
import { ArrowDown, ArrowUp, GripVertical } from "lucide-react";

import { cn } from "@/shared/lib/utils";

import { Button, Checkbox } from "../atoms";

interface ToggleRowProps {
  icon: ReactNode;
  label: string;
  checked: boolean;
  onToggle: (checked: boolean) => void;
  /** Lets the parent measure the row while it is dragged. */
  rowRef?: Ref<HTMLLIElement>;
  /** Present on rows that can be dragged; spread onto the grip. */
  onHandlePointerDown?: (event: PointerEvent) => void;
  dragging?: boolean;
  /** Keyboard alternative to dragging. Undefined disables the button. */
  onMoveUp?: () => void;
  onMoveDown?: () => void;
}

/** A checkable row with an icon, a drag handle, and up/down buttons. */
export function ToggleRow({
  icon,
  label,
  checked,
  onToggle,
  rowRef,
  onHandlePointerDown,
  dragging = false,
  onMoveUp,
  onMoveDown,
}: ToggleRowProps) {
  return (
    <li
      ref={rowRef}
      className={cn(
        "flex items-center gap-2 border-b bg-background px-4 py-2 transition-shadow",
        dragging && "relative z-10 shadow-md",
      )}
    >
      <span
        aria-hidden
        onPointerDown={onHandlePointerDown}
        className={cn(
          "flex size-6 shrink-0 touch-none items-center justify-center text-muted-foreground",
          onHandlePointerDown
            ? "cursor-grab hover:text-foreground active:cursor-grabbing"
            : "opacity-30",
        )}
      >
        <GripVertical className="size-4" />
      </span>
      <label className="flex min-w-0 flex-1 cursor-pointer items-center gap-3 text-sm">
        <Checkbox
          checked={checked}
          onChange={(event) => onToggle(event.target.checked)}
        />
        <span className="text-muted-foreground [&_svg]:size-4">{icon}</span>
        <span className="truncate">{label}</span>
      </label>
      <div className="flex shrink-0 gap-0.5">
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={`Move ${label} up`}
          disabled={!onMoveUp}
          onClick={onMoveUp}
        >
          <ArrowUp />
        </Button>
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={`Move ${label} down`}
          disabled={!onMoveDown}
          onClick={onMoveDown}
        >
          <ArrowDown />
        </Button>
      </div>
    </li>
  );
}
