import type { ReactNode } from "react";

import { Button } from "../atoms";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  icon: ReactNode;
}

interface SegmentedControlProps<T extends string> {
  label: string;
  value: T;
  options: readonly SegmentedOption<T>[];
  onChange: (value: T) => void;
}

/** A small icon-only choice between a few options (like a radio group). */
export function SegmentedControl<T extends string>({
  label,
  value,
  options,
  onChange,
}: SegmentedControlProps<T>) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="flex shrink-0 gap-0.5 rounded-lg bg-muted p-0.5"
    >
      {options.map((option) => (
        <Button
          key={option.value}
          role="radio"
          aria-checked={option.value === value}
          aria-label={option.label}
          title={option.label}
          variant={option.value === value ? "default" : "ghost"}
          size="icon-sm"
          className={
            option.value === value
              ? "shadow-sm"
              : "text-muted-foreground hover:text-foreground"
          }
          onClick={() => onChange(option.value)}
        >
          {option.icon}
        </Button>
      ))}
    </div>
  );
}
