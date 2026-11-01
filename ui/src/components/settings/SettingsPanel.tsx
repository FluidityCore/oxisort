import type { ReactNode } from "react";

/**
 * Sections laid straight on the page, two per row when there is room, each opened by a hairline
 * and a heading that outweighs the labels under it. Controls inside a section keep one rhythm, and
 * prose keeps a readable measure. A page's only section keeps a form's width, without the hairline
 * and the heading, which would repeat the page title.
 */
const LAYOUT = [
  "gap-x-12 gap-y-10",
  "[&>section]:gap-4 [&>section]:border-t [&>section]:pt-5",
  "[&>section>h3]:text-base [&>section>h3]:font-semibold",
  "[&_p]:max-w-[65ch]",
  "[&>section:only-child]:col-span-full [&>section:only-child]:max-w-2xl",
  "[&>section:only-child]:border-t-0 [&>section:only-child]:pt-0 [&>section:only-child>h3]:sr-only",
].join(" ");

type SettingsPanelProps = { active: boolean; children: ReactNode };

/** A settings page that stays mounted while hidden, so edits on it aren't lost. */
export function SettingsPanel({ active, children }: SettingsPanelProps) {
  return (
    <div
      hidden={!active}
      className={`${active ? "grid" : "hidden"} items-start @3xl:grid-cols-2 ${LAYOUT}`}
    >
      {children}
    </div>
  );
}
