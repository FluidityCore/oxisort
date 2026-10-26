import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";

/** Longer than this, the description starts collapsed. */
const COLLAPSE_CHARS = 300;
const COLLAPSE_LINES = 6;

function isLong(text: string): boolean {
  return text.length > COLLAPSE_CHARS || text.split("\n").length > COLLAPSE_LINES;
}

/** Plain-text description, collapsed behind "Show more" when it is long. */
export function ModDescription({ text }: { text: string }) {
  const { t } = useTranslation();
  const [expanded, setExpanded] = useState(false);
  const collapsible = isLong(text);
  return (
    <section aria-label={t("mods.description.label")} className="flex flex-col items-start gap-1">
      <p
        data-testid="mod-description"
        className={`text-xs whitespace-pre-wrap break-words ${collapsible && !expanded ? "line-clamp-6" : ""}`}
      >
        {text}
      </p>
      {collapsible && (
        <Button variant="link" size="xs" className="px-0" onClick={() => setExpanded(!expanded)}>
          {expanded ? t("mods.description.showLess") : t("mods.description.showMore")}
        </Button>
      )}
    </section>
  );
}
