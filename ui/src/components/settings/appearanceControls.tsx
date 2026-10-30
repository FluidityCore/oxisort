import { useId, useState, type KeyboardEvent, type ReactNode } from "react";

import { cn } from "@/lib/utils";

export type ControlOption<T extends string> = { value: T; label: string; icon?: ReactNode };

type ControlProps<T extends string> = {
  field: string;
  label: string;
  options: ControlOption<T>[];
  value: T;
  onChange: (value: T) => void;
};

/** Left/right arrows move the choice of a radio group, like native radio buttons. */
function arrowKeys<T extends string>({ options, value, onChange }: ControlProps<T>) {
  return (event: KeyboardEvent) => {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const index = options.findIndex((option) => option.value === value);
    const next = options[(index + step + options.length) % options.length];
    if (next) onChange(next.value);
  };
}

/** A row of buttons for a handful of choices, each with an optional icon or tiny preview. */
export function Segmented<T extends string>(props: ControlProps<T>) {
  const { field, label, options, value, onChange } = props;
  const id = useId();
  return (
    <div className="flex flex-col gap-1.5 text-sm">
      <span id={id}>{label}</span>
      <div
        role="radiogroup"
        aria-labelledby={id}
        data-testid={`appearance-${field}`}
        onKeyDown={arrowKeys(props)}
        className="grid auto-cols-fr grid-flow-col gap-1 rounded-lg border bg-muted/40 p-1"
      >
        {options.map((option) => (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={option.value === value}
            tabIndex={option.value === value ? 0 : -1}
            onClick={() => onChange(option.value)}
            className={cn(
              "flex min-w-0 flex-col items-center gap-1 rounded-md px-2 py-1.5 text-xs transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring",
              option.value === value
                ? "bg-background text-foreground shadow-sm ring-1 ring-primary/50"
                : "text-muted-foreground hover:bg-background/60 hover:text-foreground",
            )}
          >
            {option.icon}
            <span className="truncate">{option.label}</span>
          </button>
        ))}
      </div>
    </div>
  );
}

/**
 * A slider over ordered choices. While it's dragged only the shown value changes; the choice is
 * applied once the thumb is let go, since applying it (a zoom, a font size) moves the slider itself.
 */
export function StepSlider<T extends string>(props: ControlProps<T>) {
  const { field, label, options, value } = props;
  const id = useId();
  const saved = Math.max(
    0,
    options.findIndex((option) => option.value === value),
  );
  const [draft, setDraft] = useState<number | null>(null);
  const shown = draft ?? saved;
  const commit = () => {
    const next = draft === null ? undefined : options[draft];
    setDraft(null);
    if (next && next.value !== value) props.onChange(next.value);
  };
  return (
    <div className="flex flex-col gap-1.5 text-sm">
      <span className="flex justify-between">
        <label htmlFor={id}>{label}</label>
        <span className="font-medium text-primary">{options[shown]?.label}</span>
      </span>
      <input
        id={id}
        type="range"
        min={0}
        max={options.length - 1}
        step={1}
        value={shown}
        aria-valuetext={options[shown]?.label}
        data-testid={`appearance-${field}`}
        onChange={(event) => setDraft(Number(event.target.value))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
        className="h-2 w-full cursor-pointer accent-primary"
      />
    </div>
  );
}
