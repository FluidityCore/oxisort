import { CircleAlert, RefreshCw, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";

import type {
  PatchInfo_Serialize as PatchInfo,
  PatchTarget_Serialize as PatchTarget,
} from "@/bindings";
import { Button } from "@/components/ui/button";

type PatchStatusProps = { patch: PatchInfo; onReviewed: () => void };

/**
 * Why a patch needs attention: a targeted mod changed (with its versions then and now), a path
 * finds nothing, or no target is installed. Nothing shows while the patch is fine.
 */
export function PatchStatus({ patch, onReviewed }: PatchStatusProps) {
  const { t } = useTranslation();
  if (patch.state === "ok") return null;
  const changed = patch.targets.filter((target) => target.changed);
  const broken = patch.state === "broken" || patch.state === "missingTargets";
  const Icon = broken ? CircleAlert : TriangleAlert;
  return (
    <div
      role="status"
      data-testid="patch-status"
      className={`flex flex-col gap-2 rounded-lg border p-3 text-sm ${broken ? "border-destructive/50" : "border-warning/60"}`}
    >
      <p className="flex items-center gap-2 font-medium">
        <Icon
          className={`size-4 ${broken ? "text-destructive" : "text-warning"}`}
          aria-hidden="true"
        />
        {t(`patches.status.${patch.state}.title`)}
      </p>
      <p className="max-w-[65ch] text-muted-foreground">
        {t(`patches.status.${patch.state}.body`)}
      </p>
      {changed.length > 0 && <ChangedTargets targets={changed} />}
      {patch.state === "review" && (
        <div>
          <Button size="sm" variant="outline" onClick={onReviewed}>
            <RefreshCw /> {t("patches.markReviewed")}
          </Button>
        </div>
      )}
    </div>
  );
}

function ChangedTargets({ targets }: { targets: PatchTarget[] }) {
  const { t } = useTranslation();
  return (
    <ul className="flex flex-col gap-0.5">
      {targets.map((target) => (
        <li key={target.modId}>
          {target.versionThen && target.versionNow && target.versionThen !== target.versionNow
            ? t("patches.changedVersion", {
                name: target.name,
                then: target.versionThen,
                now: target.versionNow,
              })
            : t("patches.changedFiles", { name: target.name })}
        </li>
      ))}
    </ul>
  );
}
