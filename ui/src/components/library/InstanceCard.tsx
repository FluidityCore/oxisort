import { useSortable } from "@dnd-kit/sortable";
import {
  Copy,
  Download,
  FolderOpen,
  Gamepad2,
  GripVertical,
  MoreHorizontal,
  Pencil,
  Play,
  Settings,
  Share2,
  Trash2,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ReactNode } from "react";
import type { InstanceSummary_Serialize } from "@/bindings";
import type { InstanceDialog } from "@/components/instances/InstanceDialogs";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { InstancePlaytime } from "@/components/library/InstancePlaytime";
import { useLibraryImage } from "@/hooks/useLibraryImage";

/** What a card can ask its screen to open: an instance dialog, or the instance's settings. */
export type CardDialog = InstanceDialog | "settings";

type CardProps = {
  instance: InstanceSummary_Serialize;
  onOpen: (key: string, launch?: boolean) => void;
  onDialog: (kind: CardDialog, key: string) => void;
  onBackup: (key: string) => void;
  onShare: (key: string) => void;
  onShareAnnotated: (key: string) => void;
  busy: boolean;
  reorderable: boolean;
  hero: string | null;
  list: boolean;
  revision: number;
};

export function InstanceCard({
  instance,
  hero,
  list,
  revision,
  reorderable,
  ...actions
}: CardProps) {
  const sortable = useSortable({ id: instance.key, disabled: actions.busy || !reorderable });
  const { setNodeRef, transform, transition, isDragging } = sortable;
  return (
    <article
      ref={setNodeRef}
      style={{
        transform: transform ? `translate3d(${transform.x}px, ${transform.y}px, 0)` : undefined,
        transition,
        zIndex: isDragging ? 1 : undefined,
      }}
      aria-label={instance.name}
      className={`@container flex overflow-hidden rounded-xl border bg-card ${list ? "flex-row" : "flex-col"}`}
    >
      <InstanceArtwork instance={instance} hero={hero} list={list} revision={revision} />
      <InstanceContent
        instance={instance}
        list={list}
        {...actions}
        handle={
          <InstanceDragHandle
            instance={instance}
            busy={actions.busy || !reorderable}
            {...sortable}
          />
        }
      />
    </article>
  );
}

function InstanceContent({
  instance,
  list,
  handle,
  ...actions
}: ActionProps & Pick<CardProps, "list"> & { handle: ReactNode }) {
  return (
    <div className={`flex min-w-0 flex-1 gap-3 p-4 ${list ? "items-center" : "flex-col"}`}>
      <div className="min-w-0 flex-1">
        <div className="flex items-center justify-between gap-2">
          <InstanceHeading instance={instance} />
          {!list && handle}
        </div>
        <InstanceDetails instance={instance} list={list} />
      </div>
      <div className={`flex items-center gap-2 ${list ? "shrink-0" : "w-full"}`}>
        {list && handle}
        <InstanceButtons instance={instance} list={list} {...actions} />
      </div>
    </div>
  );
}

function InstanceHeading({ instance }: Pick<CardProps, "instance">) {
  const { t } = useTranslation();
  return (
    <h2 className="min-w-0 truncate text-lg font-semibold">
      {instance.is_default ? t("instances.default") : instance.name}
      {instance.game_version && ` · ${instance.game_version}`}
    </h2>
  );
}

type HandleProps = Pick<
  ReturnType<typeof useSortable>,
  "attributes" | "listeners" | "setActivatorNodeRef"
> &
  Pick<CardProps, "instance" | "busy">;

function InstanceDragHandle({
  instance,
  busy,
  attributes,
  listeners,
  setActivatorNodeRef,
}: HandleProps) {
  const { t } = useTranslation();
  return (
    <Button
      ref={setActivatorNodeRef}
      variant="ghost"
      size="icon"
      className="shrink-0 touch-none"
      aria-label={t("instances.reorder.handle", {
        name: instance.is_default ? t("instances.default") : instance.name,
      })}
      {...attributes}
      {...listeners}
      disabled={busy}
    >
      <GripVertical />
    </Button>
  );
}

function InstanceArtwork({
  instance,
  hero,
  list,
  revision,
}: Pick<CardProps, "instance" | "hero" | "list" | "revision">) {
  const cover = useLibraryImage(instance.key, "cover", revision, instance.has_cover).data;
  const src = cover ?? hero;
  return (
    <div
      className={`shrink-0 overflow-hidden bg-muted ${list ? "m-3 h-20 w-28 self-center rounded-md @max-2xl:h-16 @max-2xl:w-16" : "h-36 w-full"}`}
    >
      {src ? (
        <img
          src={src}
          alt=""
          data-testid="instance-cover"
          data-source={cover ? "instance" : "game"}
          className="size-full object-cover"
        />
      ) : (
        <div className="flex size-full min-h-24 items-center justify-center">
          <Gamepad2 className="size-10 text-muted-foreground" aria-hidden="true" />
        </div>
      )}
    </div>
  );
}

type ActionProps = Omit<CardProps, "hero" | "list" | "revision" | "reorderable">;

function InstanceButtons({ instance, list, ...actions }: ActionProps & Pick<CardProps, "list">) {
  const { t } = useTranslation();
  return (
    <div
      className={`flex items-center gap-2 ${list ? "@max-2xl:[&_button]:px-2" : "w-full flex-wrap"}`}
    >
      <Button onClick={() => actions.onOpen(instance.key)}>
        {list && <FolderOpen className="@2xl:hidden" />}
        <span className={list ? "@max-2xl:sr-only" : undefined}>{t("app.library.open")}</span>
      </Button>
      <Button variant="outline" onClick={() => actions.onOpen(instance.key, true)}>
        <Play />
        <span className={list ? "@max-2xl:sr-only" : undefined}>{t("toolbar.play")}</span>
      </Button>
      <InstanceShareButton instance={instance} list={list} {...actions} />
      <InstanceActions instance={instance} {...actions} />
    </div>
  );
}

function InstanceShareButton({
  instance,
  list,
  onShare,
  onShareAnnotated,
  busy,
}: ActionProps & Pick<CardProps, "list">) {
  const { t } = useTranslation();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" disabled={busy}>
          <Share2 />
          <span className={list ? "@max-2xl:sr-only" : undefined}>
            {t("instances.share.label")}
          </span>
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuItem onSelect={() => onShare(instance.key)}>
          {t("toolbar.list.share")}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => onShareAnnotated(instance.key)}>
          {t("toolbar.list.shareTagged")}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function InstanceDetails({ instance, list }: Pick<CardProps, "instance" | "list">) {
  const { t } = useTranslation();
  return (
    <dl
      className={`mt-1 text-xs text-muted-foreground [&>div]:gap-1 [&>div]:whitespace-nowrap [&>div+div]:before:mr-1 [&>div+div]:before:content-['·'] ${list ? "truncate [&>div]:inline" : "flex flex-wrap gap-x-2 gap-y-1 [&>div]:inline-flex"}`}
    >
      <div>
        <dt className="inline">{t("app.library.version")}: </dt>
        <dd className="inline">{instance.game_version ?? t("app.library.unknown")}</dd>
      </div>
      <div>
        <dt className="inline">{t("app.library.activeMods")}: </dt>
        <dd className="inline">{instance.active_mod_count ?? t("app.library.unknown")}</dd>
      </div>
      <div>
        <dt className="sr-only">{t("instances.order.lastPlayed")}</dt>
        <dd className="inline">
          <InstancePlaytime instance={instance} />
        </dd>
      </div>
    </dl>
  );
}

function InstanceActions(props: ActionProps) {
  const { t } = useTranslation();
  const actions = useInstanceActions(props);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button className="ml-auto" variant="ghost" size="icon" aria-label={t("instances.actions")}>
          <MoreHorizontal />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {actions.map(({ icon: Icon, label, run, disabled }) => (
          <DropdownMenuItem key={label} disabled={disabled} onSelect={run}>
            <Icon />
            {label}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function useInstanceActions({ instance, onDialog, onBackup }: ActionProps) {
  const { t } = useTranslation();
  const actions = [
    { icon: Pencil, label: t("instances.edit.menu"), run: () => onDialog("edit", instance.key) },
    { icon: Copy, label: t("app.library.duplicate"), run: () => onDialog("clone", instance.key) },
    { icon: Download, label: t("instances.backup"), run: () => onBackup(instance.key) },
    {
      icon: Settings,
      label: t("instances.settings"),
      run: () => onDialog("settings", instance.key),
    },
    {
      icon: Trash2,
      label: t("instances.delete.menu"),
      run: () => onDialog("delete", instance.key),
      disabled: instance.is_default,
    },
  ];
  return actions;
}
