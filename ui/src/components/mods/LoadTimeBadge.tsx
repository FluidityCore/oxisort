import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { useLoadTimes } from "@/hooks/useLoadTimes";
import { loadTimeLevel, type LoadTimeLevel } from "@/lib/loadTime";

const COLORS: Record<LoadTimeLevel, string> = {
  fast: "text-green-600 dark:text-green-400",
  slow: "text-orange-600 dark:text-orange-400",
  verySlow: "text-red-600 dark:text-red-400",
};

/** How long a mod took to load the last time the game started; nothing without a report. */
export function LoadTimeBadge({ modId }: { modId: string }) {
  const { t } = useTranslation();
  const { times } = useLoadTimes();
  const ms = times?.get(modId);
  if (ms === undefined) return null;
  const level = loadTimeLevel(ms);
  return (
    <Badge
      variant="outline"
      title={t("loadTimes.title", { ms })}
      className={COLORS[level]}
      data-testid="load-time"
      data-level={level}
    >
      {ms} ms
    </Badge>
  );
}
