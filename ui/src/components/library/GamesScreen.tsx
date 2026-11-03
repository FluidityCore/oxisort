import { FolderCog, Gamepad2 } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { GameEntry } from "@/bindings";
import { ContinueBanner, RecentInstances } from "@/components/library/HomeSections";
import { LibraryHeader, LibrarySettings } from "@/components/library/LibraryHeader";
import { Button } from "@/components/ui/button";
import { useLibraryImage } from "@/hooks/useLibraryImage";
import { useRecentInstances } from "@/hooks/useRecentInstances";

type GamesScreenProps = {
  games: GameEntry[];
  onOpen: (id: string) => void;
  /** Opens an instance straight away, and launches its game when `launch` is set. */
  onOpenInstance: (key: string, launch?: boolean) => void;
  onRefresh: () => void;
};

export function GamesScreen({ games, onOpen, onOpenInstance, onRefresh }: GamesScreenProps) {
  const { t } = useTranslation();
  const [configure, setConfigure] = useState<string | null>(null);
  const [last, ...earlier] = useRecentInstances(games);
  return (
    <div className="flex min-h-0 flex-1 flex-col bg-background">
      <LibraryHeader onGames={onRefresh} onChanged={onRefresh} />
      <main className="flex flex-1 flex-col gap-8 overflow-auto p-6">
        {last && <ContinueBanner recent={last} onOpen={onOpenInstance} />}
        <RecentInstances recent={earlier.slice(0, 6)} onOpen={onOpenInstance} />
        <section aria-labelledby="home-games" className="flex flex-col gap-3">
          <h1 id="home-games" className="text-lg font-semibold">
            {t("app.library.games")}
          </h1>
          <div className="grid grid-cols-[repeat(auto-fill,minmax(320px,1fr))] gap-4">
            {games.map((game) => (
              <GameCard key={game.id} game={game} onOpen={onOpen} onConfigure={setConfigure} />
            ))}
          </div>
          {games.length === 0 && <p className="text-muted-foreground">{t("app.games.none")}</p>}
        </section>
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
  const hero = useLibraryImage(game.id, "hero").data;
  const logo = useLibraryImage(game.id, "logo").data;
  return (
    <article
      aria-label={game.name}
      className={`relative isolate overflow-hidden rounded-xl border bg-card p-4 ${hero ? "text-background dark:text-foreground" : ""} ${game.detected ? "" : "opacity-60"}`}
    >
      {hero && <GameBackground hero={hero} />}
      <button
        aria-label={game.name}
        onClick={() => onOpen(game.id)}
        className="relative flex min-h-52 w-full flex-col items-start justify-end gap-3 rounded-lg text-left outline-offset-4 focus-visible:outline-2 focus-visible:outline-ring"
      >
        <GameTitle name={game.name} hero={hero} logo={logo} />
        <GameStatus game={game} onArt={!!hero} />
      </button>
      {!game.detected && (
        <Button variant="outline" className="relative mt-4" onClick={() => onConfigure(game.id)}>
          <FolderCog />
          {t("app.body.setGameFolder")}
        </Button>
      )}
    </article>
  );
}

function GameBackground({ hero }: { hero: string }) {
  return (
    <>
      <img
        src={hero}
        alt=""
        data-testid="game-hero"
        className="absolute inset-0 size-full object-cover"
      />
      <div className="absolute inset-0 bg-linear-to-t from-foreground/95 via-foreground/65 to-foreground/10 dark:from-background/95 dark:via-background/65 dark:to-background/10" />
    </>
  );
}

function GameTitle({
  name,
  hero,
  logo,
}: {
  name: string;
  hero: string | null;
  logo: string | null;
}) {
  return (
    <>
      {!hero && !logo && (
        <Gamepad2
          data-testid="game-placeholder"
          className="size-12 text-primary"
          aria-hidden="true"
        />
      )}
      <h2 className="text-lg font-semibold">
        {logo ? (
          <img src={logo} alt={name} className="h-16 max-w-full object-contain object-left" />
        ) : (
          name
        )}
      </h2>
    </>
  );
}

function GameStatus({ game, onArt }: { game: GameEntry; onArt: boolean }) {
  const { t } = useTranslation();
  return (
    <>
      <p
        className={`text-sm ${onArt ? "text-background/85 dark:text-foreground/85" : "text-muted-foreground"}`}
      >
        {t(game.detected ? "app.library.detected" : "app.library.notDetected")}
      </p>
      <p className="text-sm">{t("app.library.instanceCount", { total: game.instance_count })}</p>
    </>
  );
}
