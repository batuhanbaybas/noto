import { useEffect, useId, useState } from "react";

import { Slider } from "../atoms";

interface SliderFieldProps {
  label: string;
  value: number;
  min: number;
  max: number;
  /** Shown after the number, e.g. "%". */
  unit?: string;
  /** Called once the user lets go, not on every step while dragging. */
  onCommit: (value: number) => void;
}

/** A labelled slider that shows its value and saves only when released. */
export function SliderField({
  label,
  value,
  min,
  max,
  unit = "",
  onCommit,
}: SliderFieldProps) {
  const id = useId();
  const [draft, setDraft] = useState(value);

  // Follow the saved value when it changes from outside.
  useEffect(() => setDraft(value), [value]);

  const commit = () => {
    if (draft !== value) onCommit(draft);
  };

  return (
    <div className="space-y-1.5">
      <div className="flex items-center justify-between text-sm">
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        <span className="text-muted-foreground tabular-nums">
          {draft}
          {unit}
        </span>
      </div>
      <Slider
        id={id}
        min={min}
        max={max}
        value={draft}
        onChange={(event) => setDraft(Number(event.target.value))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
      />
    </div>
  );
}
