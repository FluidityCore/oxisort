import { useId } from "react";

import { Checkbox } from "@/components/ui/checkbox";

type SettingToggleProps = {
  label: string;
  help?: string;
  checked: boolean;
  testId?: string;
  onChange: (checked: boolean) => void;
};

/** A checkbox with its label and, under it, what it does, which assistive tech reads as its description. */
export function SettingToggle({ label, help, checked, testId, onChange }: SettingToggleProps) {
  const helpId = useId();
  return (
    <div className="flex items-start gap-2 text-sm">
      <Checkbox
        id={`${helpId}-box`}
        className="mt-0.5"
        data-testid={testId}
        aria-describedby={help ? helpId : undefined}
        checked={checked}
        onCheckedChange={(next) => onChange(next === true)}
      />
      <span className="flex flex-col gap-0.5">
        <label htmlFor={`${helpId}-box`} className="cursor-pointer">
          {label}
        </label>
        {help && (
          <span id={helpId} className="max-w-[65ch] text-muted-foreground">
            {help}
          </span>
        )}
      </span>
    </div>
  );
}
