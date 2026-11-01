import { FolderOpen, History, Play } from "lucide-react";
import { useTranslation } from "react-i18next";

import { InstancePlaytime } from "@/components/library/InstancePlaytime";
import { Button } from "@/components/ui/button";
import { useLibraryImage } from "@/hooks/useLibraryImage";
import type { RecentInstance } from "@/hooks/useRecentInstances";

type OpenInstance = (key: string, launch?: boolean) => void;

/** The instance used last, big, with its art and a way straight back in or straight to the game. */
export function ContinueBanner({
  recent,
  onOpen,
}: {
  recent: RecentInstance;
  onOpen: OpenInstance;
}) {
  const { t } = useTranslation();
  const { game, instance } = recent;
  const hero = useLibraryImage(game.id, "hero").data;
  const cover = useLibraryImage(instance.key, "cover", 0, instance.has_cover).data;
  const logo = useLibraryImage(game.id, "logo").data;
  const art = cover ?? hero;
  return (
    <section
      aria-label={t("app.library.continue")}
      className="relative isolate flex min-h-64 overflow-hidden rounded-2xl border bg-card"
    >
      {art && <img src={art} alt="" className="absolute inset-0 -z-10 size-full object-cover" />}
      <div className="absolute inset-0 -z-10 bg-linear-to-r from-background via-background/80 to-background/10" />
      <div className="flex max-w-xl flex-col justify-end gap-3 p-8">
        <p className="text-xs font-semibold tracking-widest text-primary uppercase">
          {t("app.library.continue")}
        </p>
        <GameName name={game.name} logo={logo} />
        <h2 className="text-3xl font-bold">{instanceName(recent, t("instances.default"))}</h2>
        <InstanceFacts recent={recent} />
        <ContinueActions instanceKey={instance.key} onOpen={onOpen} />
      </div>
    </section>
  );
}

function GameName({ name, logo }: { name: string; logo: string | null }) {
  if (!logo) return <p className="text-2xl font-semibold">{name}</p>;
  return <img src={logo} alt={name} className="h-14 w-fit max-w-full object-contain object-left" />;
}

function ContinueActions({ instanceKey, onOpen }: { instanceKey: string; onOpen: OpenInstance }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap gap-2 pt-2">
      <Button size="lg" onClick={() => onOpen(instanceKey, true)}>
        <Play /> {t("toolbar.play")}
      </Button>
      <Button size="lg" variant="outline" onClick={() => onOpen(instanceKey)}>
        <FolderOpen /> {t("app.library.open")}
      </Button>
    </div>
  );
}

function instanceName({ instance }: RecentInstance, defaultName: string): string {
  return instance.is_default ? defaultName : instance.name;
}

function InstanceFacts({ recent }: { recent: RecentInstance }) {
  const { t } = useTranslation();
  const { instance } = recent;
  const facts = [
    instance.game_version && `v${instance.game_version}`,
    instance.active_mod_count !== null &&
      `${t("app.library.activeMods")}: ${instance.active_mod_count}`,
  ].filter(Boolean);
  return (
    <p className="text-sm text-muted-foreground">
      {facts.join(" · ")}
      {facts.length > 0 && " · "}
      <InstancePlaytime instance={instance} />
    </p>
  );
}

/** The other recently used instances, one click from being open again. */
export function RecentInstances({
  recent,
  onOpen,
}: {
  recent: RecentInstance[];
  onOpen: OpenInstance;
}) {
  const { t } = useTranslation();
  if (recent.length === 0) return null;
  return (
    <section aria-labelledby="home-recent" className="flex flex-col gap-3">
      <h2 id="home-recent" className="flex items-center gap-2 text-lg font-semibold">
        <History className="size-5 text-muted-foreground" /> {t("app.library.recent")}
      </h2>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(240px,1fr))] gap-3">
        {recent.map((entry) => (
          <RecentCard key={entry.instance.key} recent={entry} onOpen={onOpen} />
        ))}
      </div>
    </section>
  );
}

function RecentCard({ recent, onOpen }: { recent: RecentInstance; onOpen: OpenInstance }) {
  const { t } = useTranslation();
  const name = instanceName(recent, t("instances.default"));
  return (
    <div className="flex items-center gap-2 rounded-lg border bg-card p-3">
      <button
        onClick={() => onOpen(recent.instance.key)}
        className="flex min-w-0 flex-1 flex-col items-start rounded-md text-left outline-offset-2 focus-visible:outline-2 focus-visible:outline-ring"
      >
        <span className="truncate font-medium">{name}</span>
        <span className="truncate text-xs text-muted-foreground">{recent.game.name}</span>
        <span className="text-xs text-muted-foreground">
          <InstancePlaytime instance={recent.instance} />
        </span>
      </button>
      <Button
        size="icon"
        variant="ghost"
        aria-label={`${t("toolbar.play")}: ${name}`}
        onClick={() => onOpen(recent.instance.key, true)}
      >
        <Play />
      </Button>
    </div>
  );
}
