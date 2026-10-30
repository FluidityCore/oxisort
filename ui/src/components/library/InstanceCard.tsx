import { Copy, Download, Gamepad2, Pencil, Play, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { InstanceSummary_Serialize } from "@/bindings";
import type { InstanceDialog } from "@/components/instances/InstanceDialogs";
import { Button } from "@/components/ui/button";
import { InstanceCoverMenu, type CoverActions } from "@/components/library/InstanceCoverMenu";
import { useLibraryImage } from "@/hooks/useLibraryImage";

type CardProps = CoverActions & {
  instance: InstanceSummary_Serialize;
  onOpen: (key: string, launch?: boolean) => void;
  onDialog: (kind: InstanceDialog, key: string) => void;
  onBackup: (key: string) => void;
  hero: string | null;
  list: boolean;
  revision: number;
};

export function InstanceCard({ instance, hero, list, revision, ...actions }: CardProps) {
  const { t } = useTranslation();
  return (
    <article
      aria-label={instance.name}
      className={`flex overflow-hidden rounded-xl border bg-card ${list ? "flex-row" : "flex-col"}`}
    >
      <InstanceArtwork instance={instance} hero={hero} list={list} revision={revision} />
      <div className="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-4 p-4">
        <div className="min-w-0 flex-1">
          <h2 className="text-lg font-semibold">
            {instance.is_default ? t("instances.default") : instance.name}
          </h2>
          <InstanceDetails instance={instance} />
        </div>
        <InstanceButtons instance={instance} {...actions} />
      </div>
    </article>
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
      <InstanceActions instance={instance} {...actions} />
      <InstanceCoverMenu instanceKey={instance.key} hasCover={instance.has_cover} {...actions} />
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
  const actions = useInstanceActions(props);
  return (
    <div className="flex flex-wrap gap-1">
      {actions.map(({ icon: Icon, label, run, disabled }) => (
        <Button key={label} variant="ghost" size="sm" disabled={disabled} onClick={run}>
          <Icon />
          {label}
        </Button>
      ))}
    </div>
  );
}

function useInstanceActions({ instance, onDialog, onBackup }: ActionProps) {
  const { t } = useTranslation();
  const actions = [
    { icon: Copy, label: t("app.library.duplicate"), run: () => onDialog("clone", instance.key) },
    {
      icon: Pencil,
      label: t("instances.rename.menu"),
      run: () => onDialog("rename", instance.key),
      disabled: instance.is_default,
    },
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
