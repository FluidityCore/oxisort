import { useSortable } from "@dnd-kit/sortable";
import {
  Copy,
  Download,
  Gamepad2,
  GripVertical,
  MoreHorizontal,
  Pencil,
  Play,
  Share2,
  Trash2,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { InstanceSummary_Serialize } from "@/bindings";
import type { InstanceDialog } from "@/components/instances/InstanceDialogs";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useLibraryImage } from "@/hooks/useLibraryImage";

type CardProps = {
  instance: InstanceSummary_Serialize;
  onOpen: (key: string, launch?: boolean) => void;
  onDialog: (kind: InstanceDialog, key: string) => void;
  onBackup: (key: string) => void;
  onShare: (key: string) => void;
  busy: boolean;
  hero: string | null;
  list: boolean;
  revision: number;
};

export function InstanceCard({ instance, hero, list, revision, ...actions }: CardProps) {
  const {
    attributes,
    listeners,
    setNodeRef,
    setActivatorNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: instance.key, disabled: actions.busy });
  return (
    <article
      ref={setNodeRef}
      style={{
        transform: transform ? `translate3d(${transform.x}px, ${transform.y}px, 0)` : undefined,
        transition,
        zIndex: isDragging ? 1 : undefined,
      }}
      aria-label={instance.name}
      className={`flex overflow-hidden rounded-xl border bg-card ${list ? "flex-row" : "flex-col"}`}
    >
      <InstanceArtwork instance={instance} hero={hero} list={list} revision={revision} />
      <div className="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-4 p-4">
        <InstanceHeading instance={instance} />
        <div className="flex flex-wrap items-center gap-2">
          <InstanceDragHandle
            instance={instance}
            busy={actions.busy}
            attributes={attributes}
            listeners={listeners}
            setActivatorNodeRef={setActivatorNodeRef}
          />
          <InstanceButtons instance={instance} {...actions} />
        </div>
      </div>
    </article>
  );
}

function InstanceHeading({ instance }: Pick<CardProps, "instance">) {
  const { t } = useTranslation();
  return (
    <div className="min-w-0 flex-1">
      <h2 className="text-lg font-semibold">
        {instance.is_default ? t("instances.default") : instance.name}
      </h2>
      <InstanceDetails instance={instance} />
    </div>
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
      className="touch-none"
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
      className={`shrink-0 overflow-hidden bg-muted ${list ? "m-3 h-20 w-28 self-center rounded-md" : "h-36 w-full"}`}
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

type ActionProps = Omit<CardProps, "hero" | "list" | "revision">;

function InstanceButtons({ instance, ...actions }: ActionProps) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Button onClick={() => actions.onOpen(instance.key)}>{t("app.library.open")}</Button>
      <Button variant="outline" onClick={() => actions.onOpen(instance.key, true)}>
        <Play />
        {t("toolbar.play")}
      </Button>
      <Button
        variant="outline"
        disabled={actions.busy}
        onClick={() => actions.onShare(instance.key)}
      >
        <Share2 />
        {t("instances.share.label")}
      </Button>
      <InstanceActions instance={instance} {...actions} />
    </div>
  );
}

function InstanceDetails({ instance }: Pick<CardProps, "instance">) {
  const { t, i18n } = useTranslation();
  const used =
    instance.last_used === null
      ? t("app.library.never")
      : new Date(instance.last_used).toLocaleString(i18n.language);
  return (
    <dl className="mt-2 space-y-1 text-sm text-muted-foreground">
      <div>
        <dt className="inline">{t("app.library.version")}: </dt>
        <dd className="inline">{instance.game_version ?? t("app.library.unknown")}</dd>
      </div>
      <div>
        <dt className="inline">{t("app.library.activeMods")}: </dt>
        <dd className="inline">{instance.active_mod_count ?? t("app.library.unknown")}</dd>
      </div>
      <div>
        <dt className="inline">{t("app.library.lastUsed")}: </dt>
        <dd className="inline">{used}</dd>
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
        <Button variant="ghost" size="icon" aria-label={t("instances.actions")}>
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
      icon: Trash2,
      label: t("instances.delete.menu"),
      run: () => onDialog("delete", instance.key),
      disabled: instance.is_default,
    },
  ];
  return actions;
}
