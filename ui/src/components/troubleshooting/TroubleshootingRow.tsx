import type { ReactNode } from "react";

type TroubleshootingRowProps = { label: string; description: string; action: ReactNode };

/** One fix: what it is and what it does on the left, the button that runs it on the right. */
export function TroubleshootingRow({ label, description, action }: TroubleshootingRowProps) {
  return (
    <li className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-6 py-3 text-sm">
      <div className="flex min-w-0 flex-col gap-0.5">
        <p className="font-medium">{label}</p>
        <p className="max-w-[60ch] text-muted-foreground">{description}</p>
      </div>
      <div className="justify-self-end">{action}</div>
    </li>
  );
}

type TroubleshootingSectionProps = {
  id: string;
  title: string;
  description?: ReactNode;
  children: ReactNode;
};

/** A titled group of fixes, opened by a hairline like the sections of Settings. */
export function TroubleshootingSection({
  id,
  title,
  description,
  children,
}: TroubleshootingSectionProps) {
  return (
    <section aria-labelledby={id} className="flex flex-col gap-2 border-t pt-5">
      <h3 id={id} className="text-base font-semibold">
        {title}
      </h3>
      {description}
      <ul className="flex flex-col divide-y">{children}</ul>
    </section>
  );
}
