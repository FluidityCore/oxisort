import { Copy, Download, Pencil, Play, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { InstanceSummary_Serialize } from "@/bindings";
import type { InstanceDialog } from "@/components/instances/InstanceDialogs";
import { Button } from "@/components/ui/button";

type CardProps = {
  instance: InstanceSummary_Serialize;
  onOpen: (key: string, launch?: boolean) => void;
  onDialog: (kind: InstanceDialog, key: string) => void;
  onBackup: (key: string) => void;
};

export function InstanceCard({ instance, ...actions }: CardProps) {
  const { t } = useTranslation();
  return (
    <article
      aria-label={instance.name}
      className="flex flex-wrap items-center justify-between gap-4 rounded-xl border bg-card p-4"
    >
      <div className="min-w-0 flex-1">
        <h2 className="text-lg font-semibold">
          {instance.is_default ? t("instances.default") : instance.name}
        </h2>
        <InstanceDetails instance={instance} />
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <Button onClick={() => actions.onOpen(instance.key)}>{t("app.library.open")}</Button>
        <Button variant="outline" onClick={() => actions.onOpen(instance.key, true)}>
          <Play />
          {t("toolbar.play")}
        </Button>
        <InstanceActions instance={instance} {...actions} />
      </div>
    </article>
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

function InstanceActions({ instance, onDialog, onBackup }: Omit<CardProps, "onOpen">) {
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
