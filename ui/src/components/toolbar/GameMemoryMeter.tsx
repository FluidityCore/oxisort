import { useTranslation } from "react-i18next";

import { useGameMemory } from "@/hooks/useGameMemory";
import { formatBytes } from "@/lib/gameMemory";

/** Memory the game uses next to the play button, e.g. "6.2 GB · peak 7.1 GB"; hidden while it isn't running. */
export function GameMemoryMeter({ gameId }: { gameId: string }) {
  const { t, i18n } = useTranslation();
  const use = useGameMemory(gameId);
  if (use === null) return null;
  return (
    <span
      className="text-xs whitespace-nowrap text-muted-foreground tabular-nums"
      title={t("toolbar.memory.label")}
      data-testid="game-memory"
    >
      {t("toolbar.memory.usage", {
        current: formatBytes(use.bytes, i18n.language),
        peak: formatBytes(use.peakBytes, i18n.language),
      })}
    </span>
  );
}
