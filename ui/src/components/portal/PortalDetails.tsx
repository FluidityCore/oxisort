import { ExternalLink, LoaderCircle, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { PortalModDetails_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { PortalInstallPanel } from "@/components/portal/PortalInstallPanel";
import type { Outcome } from "@/hooks/useLoaded";
import { useOpenWebUrl } from "@/hooks/useModPages";
import type { PortalInstallState } from "@/components/portal/PortalInstallPanel";
import { formatDownloads } from "@/lib/portal";

type DetailsProps = {
  name: string | null;
  outcome: Outcome<PortalModDetails_Serialize> | null;
  loading: boolean;
  install: PortalInstallState;
};

/** The selected mod: what it is, what installing it takes and how to install it. */
export function PortalDetails({ name, outcome, loading, install }: DetailsProps) {
  const { t } = useTranslation();
  if (!name) {
    return <p className="p-3 text-sm text-muted-foreground">{t("portal.selectMod")}</p>;
  }
  if (!outcome || loading) return <LoadingDetails />;
  if (!outcome.ok) {
    return (
      <p role="alert" className="p-3 text-sm text-destructive">
        {t("portal.detailsFailed", { detail: outcome.message })}
      </p>
    );
  }
  return <DetailsBody details={outcome.data} install={install} />;
}

function LoadingDetails() {
  const { t } = useTranslation();
  return (
    <div role="status" className="flex items-center gap-2 p-3 text-sm text-muted-foreground">
      <LoaderCircle className="animate-spin" aria-hidden="true" />
      {t("portal.loadingDetails")}
    </div>
  );
}

function DetailsBody({
  details,
  install,
}: {
  details: PortalModDetails_Serialize;
  install: PortalInstallState;
}) {
  const { t } = useTranslation();
  const { info, release, plan } = details;
  return (
    <div
      className="flex min-h-0 flex-col gap-3 overflow-y-auto p-1 pr-2"
      data-testid="portal-details"
    >
      <div className="flex flex-col gap-1">
        {details.thumbnail_url && (
          <img
            src={details.thumbnail_url}
            alt=""
            className="size-24 rounded-md bg-muted object-cover"
          />
        )}
        <h3 className="text-base font-semibold">{info.title || info.name}</h3>
        <p className="text-xs text-muted-foreground">
          {t("portal.by", { owner: info.owner })} ·{" "}
          {t("portal.downloads", {
            amount: formatDownloads(info.downloads_count),
          })}
        </p>
        <PortalLink url={details.page_url} />
      </div>
      <p className="whitespace-pre-line text-sm">{info.description || info.summary}</p>
      {release ? (
        <p className="text-sm">{t("portal.chosenVersion", { version: release.version })}</p>
      ) : (
        <Warning text={t("portal.noRelease")} />
      )}
      <PlanWarnings details={details} />
      {plan.mods.length > 0 && <PlanList details={details} />}
      <PortalInstallPanel details={details} install={install} />
    </div>
  );
}

function PortalLink({ url }: { url: string }) {
  const { t } = useTranslation();
  const openUrl = useOpenWebUrl();
  return (
    <Button variant="link" size="sm" className="w-fit px-0" onClick={() => openUrl(url)}>
      <ExternalLink aria-hidden="true" />
      {t("portal.openPage")}
    </Button>
  );
}

function Warning({ text }: { text: string }) {
  return (
    <p className="flex items-start gap-2 rounded-md border border-warning/50 bg-warning/10 p-2 text-sm text-warning">
      <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      <span>{text}</span>
    </p>
  );
}

function PlanWarnings({ details }: { details: PortalModDetails_Serialize }) {
  const { t } = useTranslation();
  const { missing, conflicts } = details.plan;
  return (
    <>
      {missing.map((dep) => (
        <Warning
          key={`missing-${dep.name}`}
          text={t(`portal.missing.${dep.reason}`, {
            name: [dep.name, dep.constraint].filter(Boolean).join(" "),
            by: dep.required_by ?? details.info.name,
          })}
        />
      ))}
      {conflicts.map((conflict) => (
        <Warning
          key={`conflict-${conflict.name}-${conflict.conflicts_with}`}
          text={t("portal.conflict", { name: conflict.name, other: conflict.conflicts_with })}
        />
      ))}
    </>
  );
}

function PlanList({ details }: { details: PortalModDetails_Serialize }) {
  const { t } = useTranslation();
  return (
    <section className="flex flex-col gap-1">
      <h4 className="text-sm font-medium">{t("portal.required")}</h4>
      <ul className="flex flex-col gap-0.5 text-sm" data-testid="portal-plan">
        {details.plan.mods.map((mod) => (
          <li key={mod.name} className="flex flex-wrap items-baseline gap-x-2">
            <span className="font-mono text-xs">{mod.file_name}</span>
            {mod.installed_version && (
              <span className="text-xs text-muted-foreground">
                {t("portal.replaces", { version: mod.installed_version })}
              </span>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
