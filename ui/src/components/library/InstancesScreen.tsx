import { LayoutGrid, List, Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { GameEntry } from "@/bindings";
import { InstanceDialogs } from "@/components/instances/InstanceDialogs";
import { InstanceViewControls } from "@/components/library/InstanceViewControls";
import { useInstanceView } from "@/hooks/useInstanceView";
import { InstanceOrdering } from "@/components/library/InstanceOrdering";
import { SharedLinkDialog } from "@/components/toolbar/ListLinkDialogs";
import { useInstanceShare } from "@/hooks/useInstanceShare";
import { InstanceCard, type CardDialog } from "@/components/library/InstanceCard";
import { LibraryHeader, LibrarySettings } from "@/components/library/LibraryHeader";
import { useWindowTitle } from "@/components/window/WindowFrame";
import { Button } from "@/components/ui/button";
import { useInstanceLayout } from "@/hooks/useInstanceLayout";
import { useInstances, type InstancesApi } from "@/hooks/useInstances";
import { useLibraryImage } from "@/hooks/useLibraryImage";

type ScreenProps = {
  game: GameEntry;
  onGames: () => void;
  onOpen: (key: string, launch?: boolean) => void;
  onRefresh: () => void;
};
type Ask = (kind: CardDialog, key: string) => void;

export function InstancesScreen({ game, onGames, onOpen, onRefresh }: ScreenProps) {
  const instances = useInstances(game.id, onOpen, true);
  useWindowTitle(game.name);
  const layout = useInstanceLayout();
  const [dialog, setDialog] = useState<{ kind: CardDialog; key: string }>({
    kind: null,
    key: game.id,
  });
  const ask: Ask = (kind, key) => {
    instances.clearError();
    setDialog({ kind, key });
  };
  const refresh = () => {
    instances.reload();
    onRefresh();
  };
  return (
    <div className="flex min-h-0 flex-1 flex-col bg-background">
      <LibraryHeader game={game} settingsGame={game.id} onGames={onGames} onChanged={refresh} />
      <InstancesContent
        game={game}
        instances={instances}
        layout={layout}
        ask={ask}
        onOpen={onOpen}
        showError={!dialog.kind}
      />
      <InstanceDialogs
        gameId={game.id}
        targetKey={dialog.key}
        instances={instances}
        open={dialog.kind === "settings" ? null : dialog.kind}
        onClose={() => setDialog({ ...dialog, kind: null })}
      />
      {dialog.kind === "settings" && (
        <LibrarySettings
          key={dialog.key}
          gameId={dialog.key}
          open
          onOpenChange={(open) => !open && setDialog({ ...dialog, kind: null })}
          onChanged={refresh}
        />
      )}
    </div>
  );
}

type ContentProps = {
  game: GameEntry;
  instances: InstancesApi;
  layout: ReturnType<typeof useInstanceLayout>;
  ask: Ask;
  onOpen: ScreenProps["onOpen"];
  showError: boolean;
};

function InstancesContent({ game, instances, layout, ask, onOpen, showError }: ContentProps) {
  const { t } = useTranslation();
  const view = useInstanceView(game.id, instances.summaries);
  return (
    <main className="flex-1 overflow-auto p-6">
      <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
        <h1 className="text-2xl font-semibold">
          {t("app.library.instances", { game: game.name })}
        </h1>
        <LayoutControls {...layout} onRestore={() => void instances.actions.restore()} />
      </div>
      <InstanceViewControls {...view} />
      {instances.loading && <p role="status">{t("common.loading")}</p>}
      {instances.error && showError && (
        <p role="alert" className="text-destructive">
          {instances.error}
        </p>
      )}
      <InstanceGrid
        game={game}
        instances={{ ...instances, summaries: view.visible }}
        layout={layout}
        ask={ask}
        onOpen={onOpen}
        reorderable={view.reorderable}
      />
    </main>
  );
}

function LayoutControls({
  layout,
  change,
  onRestore,
}: ReturnType<typeof useInstanceLayout> & { onRestore: () => void }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap gap-1">
      <Button variant="outline" aria-pressed={layout === "cards"} onClick={() => change("cards")}>
        <LayoutGrid />
        {t("app.library.cards")}
      </Button>
      <Button variant="outline" aria-pressed={layout === "list"} onClick={() => change("list")}>
        <List />
        {t("app.library.list")}
      </Button>
      <Button variant="outline" onClick={onRestore}>
        {t("instances.restore")}
      </Button>
    </div>
  );
}

type GridProps = Omit<ContentProps, "showError"> & { reorderable: boolean };

function InstanceGrid(props: GridProps) {
  const sharing = useInstanceShare();
  return (
    <>
      <InstanceOrdering
        instances={props.instances.summaries}
        onReorder={props.instances.actions.reorder}
        disabled={!props.reorderable}
      >
        {(busy) => (
          <InstanceCards
            {...props}
            busy={busy || sharing.busy}
            onShare={(key) => void sharing.share(key)}
            onShareAnnotated={(key) => sharing.prepareShare(key)}
          />
        )}
      </InstanceOrdering>
      <SharedLinkDialog actions={sharing} />
    </>
  );
}

type CardsProps = GridProps & {
  busy: boolean;
  onShare: (key: string) => void;
  onShareAnnotated: (key: string) => void;
};

function InstanceCards(props: CardsProps) {
  const { game, instances, layout, ask, onOpen, busy, onShare, onShareAnnotated } = props;
  const hero = useLibraryImage(game.id, "hero").data;
  const className =
    layout.layout === "cards"
      ? "grid grid-cols-[repeat(auto-fill,minmax(min(100%,380px),1fr))] gap-4"
      : "flex flex-col gap-3";
  return (
    <div className={className}>
      {instances.summaries.map((instance) => (
        <InstanceCard
          key={instance.key}
          instance={instance}
          hero={hero}
          list={layout.layout === "list"}
          revision={instances.version}
          onOpen={onOpen}
          onDialog={ask}
          onBackup={(key) => void instances.actions.backup(key)}
          onShare={onShare}
          onShareAnnotated={onShareAnnotated}
          busy={busy}
          reorderable={props.reorderable}
        />
      ))}
      <NewInstanceButton onClick={() => ask("new", game.id)} />
    </div>
  );
}

function NewInstanceButton({ onClick }: { onClick: () => void }) {
  const { t } = useTranslation();
  return (
    <Button variant="outline" className="h-auto min-h-24 border-dashed" onClick={onClick}>
      <Plus />
      {t("instances.new.title")}
    </Button>
  );
}
