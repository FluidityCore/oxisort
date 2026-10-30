import { FolderCog, Gamepad2 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { GameEntry } from "@/bindings";
import { LibraryHeader, LibrarySettings } from "@/components/library/LibraryHeader";
import { Button } from "@/components/ui/button";

type GamesScreenProps = { games: GameEntry[]; onOpen: (id: string) => void; onRefresh: () => void };

export function GamesScreen({ games, onOpen, onRefresh }: GamesScreenProps) {
  const { t } = useTranslation();
  const [configure, setConfigure] = useState<string | null>(null);
  return (
    <div className="flex h-screen flex-col bg-background">
      <LibraryHeader onGames={onRefresh} settingsGame={games[0]?.id} onChanged={onRefresh} />
      <main className="flex-1 overflow-auto p-6">
        <h1 className="mb-6 text-2xl font-semibold">{t("app.library.games")}</h1>
        <div className="grid grid-cols-[repeat(auto-fill,minmax(240px,1fr))] gap-4">
          {games.map((game) => (
            <GameCard key={game.id} game={game} onOpen={onOpen} onConfigure={setConfigure} />
          ))}
        </div>
        {games.length === 0 && <p className="text-muted-foreground">{t("app.games.none")}</p>}
      </main>
      {configure && (
        <LibrarySettings
          key={configure}
          gameId={configure}
          open
          onOpenChange={(open) => !open && setConfigure(null)}
          onChanged={onRefresh}
        />
      )}
    </div>
  );
}

type CardProps = {
  game: GameEntry;
  onOpen: (id: string) => void;
  onConfigure: (id: string) => void;
};

function GameCard({ game, onOpen, onConfigure }: CardProps) {
  const { t } = useTranslation();
  return (
    <article
      aria-label={game.name}
      className={`rounded-xl border bg-card p-4 ${game.detected ? "" : "opacity-60"}`}
    >
      <button
        onClick={() => onOpen(game.id)}
        className="flex w-full flex-col items-start gap-3 rounded-lg text-left outline-offset-4 focus-visible:outline-2 focus-visible:outline-ring"
      >
        <Gamepad2 className="size-12 text-primary" aria-hidden="true" />
        <h2 className="text-lg font-semibold">{game.name}</h2>
        <p className="text-sm text-muted-foreground">
          {t(game.detected ? "app.library.detected" : "app.library.notDetected")}
        </p>
        <p className="text-sm">{t("app.library.instanceCount", { total: game.instance_count })}</p>
      </button>
      {!game.detected && (
        <Button variant="outline" className="mt-4" onClick={() => onConfigure(game.id)}>
          <FolderCog />
          {t("app.body.setGameFolder")}
        </Button>
      )}
    </article>
  );
}
