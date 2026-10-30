import {
  Check,
  ChevronDown,
  Code,
  Download,
  FolderCog,
  Gamepad2,
  Image,
  Languages,
  ListOrdered,
  Palette,
  RefreshCw,
  SlidersHorizontal,
} from "lucide-react";
import { useEffect, useState, type ComponentType } from "react";
import { useTranslation } from "react-i18next";

import { commands, type GameEntry, type Instance } from "@/bindings";
import {
  GAME_TABS,
  GENERAL_TABS,
  TOOL_TABS,
  type AppTab,
  type GameTab,
  type SettingsPage,
} from "@/components/settings/settingsPages";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { gameOf } from "@/lib/games";

const ICONS: Record<AppTab | GameTab, ComponentType> = {
  appearance: Palette,
  language: Languages,
  behavior: SlidersHorizontal,
  updates: RefreshCw,
  steamcmd: Download,
  textures: Image,
  editor: Code,
  paths: FolderCog,
  game: Gamepad2,
  sorting: ListOrdered,
};

type GameGroup = { game: GameEntry; instances: Instance[] };

/** Every registered game with its instances, loaded each time the dialog opens. */
function useGameGroups(): GameGroup[] {
  const [groups, setGroups] = useState<GameGroup[]>([]);
  useEffect(() => {
    void commands.listGames().then(async (games) => {
      if (games.status === "error") return;
      const listed = await Promise.all(games.data.map((game) => commands.listInstances(game.id)));
      setGroups(
        games.data.map((game, index) => {
          const instances = listed[index];
          return { game, instances: instances?.status === "ok" ? instances.data : [] };
        }),
      );
    });
  }, []);
  return groups;
}

type SidebarProps = {
  page: SettingsPage;
  /** The instance the dialog was opened from, if any. */
  contextKey: string | null;
  onNavigate: (page: SettingsPage) => void;
};

export function SettingsSidebar({ page, contextKey, onNavigate }: SidebarProps) {
  const { t } = useTranslation();
  const groups = useGameGroups();
  return (
    <nav
      aria-label={t("settings.title")}
      className="flex min-h-0 flex-col gap-4 overflow-y-auto border-r bg-muted/30 p-3"
    >
      <AppSidebarGroup
        title={t("settings.general")}
        tabs={GENERAL_TABS}
        {...{ page, onNavigate }}
      />
      <AppSidebarGroup title={t("settings.tools")} tabs={TOOL_TABS} {...{ page, onNavigate }} />
      {groups.map((group) => (
        <GameSidebarGroup
          key={group.game.id}
          group={group}
          page={page}
          contextKey={contextKey}
          onNavigate={onNavigate}
        />
      ))}
    </nav>
  );
}

type AppGroupProps = Pick<SidebarProps, "page" | "onNavigate"> & {
  title: string;
  tabs: readonly AppTab[];
};

function AppSidebarGroup({ title, tabs, page, onNavigate }: AppGroupProps) {
  return (
    <SidebarGroup title={title}>
      {tabs.map((tab) => (
        <SidebarItem
          key={tab}
          tab={tab}
          current={page.kind === "app" && page.tab === tab}
          onClick={() => onNavigate({ kind: "app", tab })}
        />
      ))}
    </SidebarGroup>
  );
}

type GameGroupProps = SidebarProps & { group: GameGroup };

function GameSidebarGroup({ group, page, contextKey, onNavigate }: GameGroupProps) {
  const { game, instances } = group;
  const inGame = page.kind === "game" && gameOf(page.key) === game.id;
  const key = inGame
    ? page.key
    : contextKey && gameOf(contextKey) === game.id
      ? contextKey
      : game.id;
  const go = (next: string, tab: GameTab) => onNavigate({ kind: "game", key: next, tab });
  return (
    <SidebarGroup title={game.name}>
      <InstancePicker
        instances={instances}
        selected={key}
        onSelect={(next) => go(next, inGame ? page.tab : "paths")}
      />
      {GAME_TABS.map((tab) => (
        <SidebarItem
          key={tab}
          tab={tab}
          current={inGame && page.tab === tab}
          onClick={() => go(key, tab)}
        />
      ))}
    </SidebarGroup>
  );
}

function SidebarGroup({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5">
      <h3 className="truncate px-2 pb-1 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
        {title}
      </h3>
      {children}
    </div>
  );
}

type ItemProps = { tab: AppTab | GameTab; current: boolean; onClick: () => void };

function SidebarItem({ tab, current, onClick }: ItemProps) {
  const { t } = useTranslation();
  const Icon = ICONS[tab];
  return (
    <Button
      variant={current ? "secondary" : "ghost"}
      size="sm"
      className="justify-start"
      aria-current={current ? "page" : undefined}
      onClick={onClick}
    >
      <Icon />
      {t(`settings.tabs.${tab}`)}
    </Button>
  );
}

type PickerProps = { instances: Instance[]; selected: string; onSelect: (key: string) => void };

/** Which instance of the game the pages below it edit. */
function InstancePicker({ instances, selected, onSelect }: PickerProps) {
  const { t } = useTranslation();
  const name = (instance: Instance) =>
    instance.is_default ? t("instances.default") : instance.name;
  const current = instances.find((instance) => instance.key === selected);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          variant="outline"
          size="sm"
          className="mb-1 justify-between"
          aria-label={t("instances.label")}
        >
          <span className="truncate">{current ? name(current) : t("instances.default")}</span>
          <ChevronDown />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        {instances.map((instance) => (
          <DropdownMenuItem key={instance.key} onSelect={() => onSelect(instance.key)}>
            <Check className={instance.key === selected ? "" : "invisible"} />
            {name(instance)}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
