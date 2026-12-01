import { Check, LoaderCircle, Upload, X } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { InstallPlan_Serialize, PortalModDetails_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import type { usePortalInstall } from "@/hooks/usePortalInstall";
import { useOpenWebUrl } from "@/hooks/useModPages";
import {
  fileLabel,
  installedNames,
  neededZips,
  type DropFailure,
  type DropSummary,
} from "@/lib/portal";
import { cn } from "@/lib/utils";

export type PortalInstallState = {
  actions: ReturnType<typeof usePortalInstall>;
  /** Whether the game holds a portal session; `null` while it is being read. */
  session: boolean | null;
  /** Whether files are being dragged over the window. */
  hovering: boolean;
};

type PanelProps = { details: PortalModDetails_Serialize; install: PortalInstallState };

/** One click with the game's session; without one, the zips to bring and a place to drop them. */
export function PortalInstallPanel({ details, install }: PanelProps) {
  const { t } = useTranslation();
  const { actions, session } = install;
  if (details.plan.mods.length === 0) {
    return <p className="text-sm text-muted-foreground">{t("portal.nothingToInstall")}</p>;
  }
  if (session === null) return null;
  if (session && !actions.expired) {
    return <OneClickInstall name={details.info.name} actions={actions} />;
  }
  return <ZipsToDrop plan={details.plan} install={install} />;
}

function OneClickInstall({
  name,
  actions,
}: {
  name: string;
  actions: ReturnType<typeof usePortalInstall>;
}) {
  const { t } = useTranslation();
  return (
    <div className="flex items-center gap-3">
      <Button disabled={actions.busy} onClick={() => void actions.install(name)}>
        {actions.busy && <LoaderCircle className="animate-spin" aria-hidden="true" />}
        {actions.busy ? t("portal.installing") : t("portal.install")}
      </Button>
      <span role="status" className="text-xs text-muted-foreground">
        {actions.busy ? t("portal.installingHint") : ""}
      </span>
    </div>
  );
}

/** The zips of `plan` to get by hand, with a place to drop them and what came of it. */
export function ZipsToDrop({
  plan,
  install,
}: {
  plan: InstallPlan_Serialize;
  install: PortalInstallState;
}) {
  const { t } = useTranslation();
  const { actions, hovering } = install;
  const expected = plan.mods.map((mod) => mod.file_name);
  return (
    <section className="flex flex-col gap-3" data-testid="portal-zips">
      <h4 className="text-sm font-medium">{t("portal.noSession.title")}</h4>
      <p className="text-sm text-muted-foreground">
        {actions.expired ? t("portal.sessionExpired") : t("portal.noSession.explain")}
      </p>
      <NeededList plan={plan} dropped={actions.dropped} />
      <div
        className={cn(
          "flex flex-col items-center gap-2 rounded-lg border-2 border-dashed p-4 text-center text-sm",
          hovering ? "border-primary bg-primary/10" : "border-border text-muted-foreground",
        )}
      >
        <Upload aria-hidden="true" />
        <p>{t("portal.noSession.drop")}</p>
        <Button
          variant="outline"
          disabled={actions.busy}
          onClick={() => void actions.choose(expected)}
        >
          {actions.busy && <LoaderCircle className="animate-spin" aria-hidden="true" />}
          {t("portal.noSession.choose")}
        </Button>
      </div>
      {actions.dropped && <DropResult summary={actions.dropped} />}
    </section>
  );
}

function NeededList({
  plan,
  dropped,
}: {
  plan: InstallPlan_Serialize;
  dropped: DropSummary | null;
}) {
  const openUrl = useOpenWebUrl();
  const { t } = useTranslation();
  return (
    <ul className="flex flex-col gap-1" aria-label={t("portal.noSession.needed")}>
      {neededZips(plan.mods).map(({ fileName, pageUrl }) => {
        const done = dropped !== null && !dropped.missing.includes(fileName);
        return (
          <li key={fileName} className="flex items-center gap-2 text-sm">
            {done && (
              <Check className="size-4 text-primary" aria-label={t("portal.noSession.done")} />
            )}
            <span className="font-mono text-xs">{fileName}</span>
            <Button variant="link" size="xs" onClick={() => openUrl(pageUrl)}>
              {t("portal.noSession.openPage")}
            </Button>
          </li>
        );
      })}
    </ul>
  );
}

function DropResult({ summary }: { summary: DropSummary }) {
  const { t } = useTranslation();
  return (
    <div role="status" className="flex flex-col gap-1 text-sm" data-testid="portal-drop-result">
      {summary.installed.length > 0 && (
        <p className="flex items-start gap-2">
          <Check className="mt-0.5 size-4 shrink-0 text-primary" aria-hidden="true" />
          {t("portal.drop.installed", { names: installedNames(summary.installed) })}
        </p>
      )}
      {summary.failed.map((file) => (
        <FailedFile key={file.path} file={file} />
      ))}
      {summary.missing.length > 0 && (
        <p className="text-warning">
          {t("portal.drop.stillMissing", { files: summary.missing.join(", ") })}
        </p>
      )}
    </div>
  );
}

function FailedFile({ file }: { file: DropFailure }) {
  const { t } = useTranslation();
  return (
    <p className="flex items-start gap-2 text-destructive">
      <X className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      {t("portal.drop.failedFile", {
        file: fileLabel(file.path),
        reason: t(`portal.drop.error.${file.kind}`, { detail: file.detail }),
      })}
    </p>
  );
}
