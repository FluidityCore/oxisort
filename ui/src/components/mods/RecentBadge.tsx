import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import type { RecentMark } from "@/lib/recentUpdates";

/** Marks a mod updated recently; for a Workshop mod, clicking it opens the changelog. */
export function RecentBadge({ recent }: { recent: RecentMark | undefined }) {
  const { t } = useTranslation();
  if (!recent) return null;
  const { days, onOpen } = recent;
  if (!onOpen) {
    return (
      <span
        title={t("recent.row.title", { days })}
        className="text-muted-foreground"
        data-testid="recent-mark"
      >
        <RefreshCw className="size-3.5" />
      </span>
    );
  }
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      title={t("recent.row.openChangelog", { days })}
      aria-label={t("recent.row.openChangelog", { days })}
      data-testid="recent-mark"
      onClick={(event) => {
        event.stopPropagation();
        onOpen();
      }}
    >
      <RefreshCw />
    </Button>
  );
}
