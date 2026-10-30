import { ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { GameEntry } from "@/bindings";
import { InstanceSelect } from "@/components/instances/InstanceSelect";
import { Button } from "@/components/ui/button";

type BreadcrumbsProps = {
  game?: GameEntry;
  gameId?: string;
  onGames: () => void;
  onInstances?: () => void;
  onSelect?: (key: string) => void;
};

export function Breadcrumbs({ game, gameId, onGames, onInstances, onSelect }: BreadcrumbsProps) {
  const { t } = useTranslation();
  return (
    <nav aria-label={t("app.library.navigation")} className="flex items-center gap-1">
      <Button variant="ghost" size="sm" onClick={onGames}>
        Oxisort
      </Button>
      {game && (
        <>
          <ChevronRight aria-hidden="true" className="size-4 text-muted-foreground" />
          <Button
            variant="ghost"
            size="sm"
            onClick={onInstances}
            aria-current={gameId ? undefined : "page"}
          >
            {game.name}
          </Button>
        </>
      )}
      {gameId && onSelect && (
        <>
          <ChevronRight aria-hidden="true" className="size-4 text-muted-foreground" />
          <InstanceSelect gameId={gameId} onSelect={onSelect} />
        </>
      )}
    </nav>
  );
}
