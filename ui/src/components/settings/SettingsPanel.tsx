import type { ReactNode } from "react";

/** Each section is a card, two per row when there is room; a page's only section spans the row and drops its heading, which repeats the page title. */
const CARDS =
  "gap-4 [&>section]:rounded-lg [&>section]:border [&>section]:bg-card [&>section]:p-4 [&>section:only-child]:col-span-full [&>section:only-child>h3]:sr-only";
/** Sections laid straight on the page, for pages that bring their own structure. */
const PLAIN = "gap-x-10 gap-y-8";

type SettingsPanelProps = { active: boolean; plain?: boolean; children: ReactNode };

/** A settings page that stays mounted while hidden, so edits on it aren't lost. */
export function SettingsPanel({ active, plain = false, children }: SettingsPanelProps) {
  return (
    <div
      role="tabpanel"
      hidden={!active}
      className={`${active ? "grid" : "hidden"} items-start @3xl:grid-cols-2 ${plain ? PLAIN : CARDS}`}
    >
      {children}
    </div>
  );
}
