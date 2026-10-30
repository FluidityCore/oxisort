import { ChevronRight, House } from "lucide-react";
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
  // On the games screen itself there is nowhere to go back to, and its title already says where you are.
  if (!game) return <span />;
  return (
    <nav aria-label={t("app.library.navigation")} className="flex shrink-0 items-center gap-1">
      <Button variant="ghost" size="sm" onClick={onGames}>
        <House /> {t("app.library.games")}
      </Button>
      <ChevronRight aria-hidden="true" className="size-4 text-muted-foreground" />
      <Button
        variant="ghost"
        size="sm"
        onClick={onInstances}
        aria-current={gameId ? undefined : "page"}
      >
        {game.name}
      </Button>
      {gameId && onSelect && (
        <>
          <ChevronRight aria-hidden="true" className="size-4 text-muted-foreground" />
          <InstanceSelect gameId={gameId} onSelect={onSelect} />
        </>
      )}
    </nav>
  );
}
