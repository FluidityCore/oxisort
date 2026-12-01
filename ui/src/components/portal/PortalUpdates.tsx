import { CircleCheck, ExternalLink, LoaderCircle, RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { PortalUpdate } from "@/bindings";
import { ZipsToDrop, type PortalInstallState } from "@/components/portal/PortalInstallPanel";
import { Button } from "@/components/ui/button";
import { useOpenWebUrl } from "@/hooks/useModPages";
import type { PortalUpdates } from "@/hooks/usePortalUpdates";

type UpdatesProps = { updates: PortalUpdates; install: PortalInstallState };

/** The installed mods with a newer version on the portal, to update one by one or all at once. */
export function PortalUpdatesTab({ updates, install }: UpdatesProps) {
  const { t } = useTranslation();
  const { outcome, loading } = updates.list;
  if (!outcome) return <Checking />;
  if (!outcome.ok) {
    return (
      <p role="alert" className="p-3 text-sm text-destructive">
        {t("portal.updates.failed", { detail: outcome.message })}
      </p>
    );
  }
  const pending = outcome.data.filter((update) => !updates.gone.has(update.name));
  return (
    <div className="flex min-h-0 flex-col gap-3 overflow-y-auto" aria-busy={loading}>
      <UpdatesHeader
        count={pending.length}
        busy={loading || install.actions.busy}
        onCheck={updates.recheck}
        onAll={() => void updates.run(pending.map((update) => update.name))}
      />
      {pending.length === 0 ? (
        <UpToDate />
      ) : (
        <UpdateList pending={pending} updates={updates} install={install} />
      )}
      {updates.target && <PlanZips updates={updates} install={install} />}
    </div>
  );
}

function Checking() {
  const { t } = useTranslation();
  return (
    <div role="status" className="flex items-center gap-2 p-3 text-sm text-muted-foreground">
      <LoaderCircle className="animate-spin" aria-hidden="true" />
      {t("portal.updates.checking")}
    </div>
  );
}

function UpToDate() {
  const { t } = useTranslation();
  return (
    <p className="flex items-center gap-2 p-3 text-sm text-muted-foreground">
      <CircleCheck className="size-4" aria-hidden="true" />
      {t("portal.updates.none")}
    </p>
  );
}

type HeaderProps = { count: number; busy: boolean; onCheck: () => void; onAll: () => void };

function UpdatesHeader({ count, busy, onCheck, onAll }: HeaderProps) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Button variant="outline" disabled={busy} onClick={onCheck}>
        <RefreshCw aria-hidden="true" />
        {t("portal.updates.check")}
      </Button>
      <Button disabled={busy || count === 0} onClick={onAll}>
        {busy && <LoaderCircle className="animate-spin" aria-hidden="true" />}
        {t("portal.updates.updateAll")}
      </Button>
    </div>
  );
}

function UpdateList({ pending, updates, install }: UpdatesProps & { pending: PortalUpdate[] }) {
  return (
    <ul className="flex flex-col gap-1" data-testid="portal-updates">
      {pending.map((update) => (
        <UpdateRow
          key={update.name}
          update={update}
          busy={install.actions.busy}
          onUpdate={() => void updates.run([update.name])}
        />
      ))}
    </ul>
  );
}

type RowProps = { update: PortalUpdate; busy: boolean; onUpdate: () => void };

function UpdateRow({ update, busy, onUpdate }: RowProps) {
  const { t } = useTranslation();
  const openUrl = useOpenWebUrl();
  return (
    <li className="flex items-center gap-2 rounded-lg border p-2 text-sm">
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="truncate font-medium">{update.title}</span>
        <span className="text-xs text-muted-foreground">
          {t("portal.updates.versions", {
            installed: update.installed_version,
            latest: update.latest_version,
          })}
        </span>
      </span>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("portal.openPage")}
        title={t("portal.openPage")}
        onClick={() => openUrl(update.page_url)}
      >
        <ExternalLink />
      </Button>
      <Button variant="outline" size="sm" disabled={busy} onClick={onUpdate}>
        {t("portal.updates.update")}
      </Button>
    </li>
  );
}

function PlanZips({ updates, install }: UpdatesProps) {
  const { t } = useTranslation();
  const { outcome, loading } = updates.plan;
  if (!outcome || loading) return <Checking />;
  if (!outcome.ok) {
    return (
      <p role="alert" className="text-sm text-destructive">
        {t("portal.updates.failed", { detail: outcome.message })}
      </p>
    );
  }
  return <ZipsToDrop plan={outcome.data} install={install} />;
}
