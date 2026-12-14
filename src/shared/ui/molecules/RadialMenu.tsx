import type { ReactNode } from "react";

import { Button } from "../atoms";

export interface RadialMenuItem {
  id: string;
  label: string;
  icon: ReactNode;
}

/** Which way the fan opens: 1 is right/down, -1 is left/up. */
export interface RadialDirection {
  dx: 1 | -1;
  dy: 1 | -1;
}

interface RadialMenuProps {
  items: readonly RadialMenuItem[];
  open: boolean;
  direction: RadialDirection;
  /** Distance of the items from the center, in pixels. */
  radius: number;
  onSelect: (id: string) => void;
}

const STAGGER_MS = 35;

/**
 * Buttons spread over a quarter circle like a hand fan. Place it with its
 * (0, 0) at the point the fan grows from; the parent owns that position. The
 * first item sits on the horizontal axis and the last one on the vertical.
 */
export function RadialMenu({
  items,
  open,
  direction,
  radius,
  onSelect,
}: RadialMenuProps) {
  const step = items.length > 1 ? 90 / (items.length - 1) : 0;

  return (
    <div role="menu" aria-label="Quick actions" aria-hidden={!open}>
      {items.map((item, index) => {
        const angle = (index * step * Math.PI) / 180;
        const x = direction.dx * Math.cos(angle) * radius;
        const y = direction.dy * Math.sin(angle) * radius;
        return (
          <Button
            key={item.id}
            role="menuitem"
            variant="secondary"
            aria-label={item.label}
            title={item.label}
            tabIndex={open ? 0 : -1}
            disabled={!open}
            onClick={() => onSelect(item.id)}
            style={{
              transform: open
                ? `translate(${x}px, ${y}px) scale(1)`
                : "translate(0, 0) scale(0.4)",
              transitionDelay: open ? `${index * STAGGER_MS}ms` : "0ms",
            }}
            className="absolute -top-5.5 -left-5.5 size-11 rounded-full shadow-lg transition-[transform,opacity] duration-200 ease-out disabled:opacity-0 [&_svg:not([class*='size-'])]:size-5"
          >
            {item.icon}
          </Button>
        );
      })}
    </div>
  );
}
