import { useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { extraFields, formatBytes, formatModified } from "@/lib/modDetails";
import type { FolderStats, Mod } from "@/lib/types";

/** Long enough that moving the pointer over rows while scrolling doesn't flash tooltips. */
const HOVER_DELAY_MS = 600;

type ModTooltipProps = {
  mod: Mod;
  /** Folder size and newest file time, once the backend has measured them. */
  stats: FolderStats | undefined;
  /** Keeps the tooltip closed, e.g. while a drag is in progress. */
  disabled: boolean;
  /** The row the tooltip belongs to; it must accept a ref and pointer events. */
  children: ReactNode;
};

/** Shows the mod's data after hovering its row. The content only exists while open. */
export function ModTooltip({ mod, stats, disabled, children }: ModTooltipProps) {
  const [open, setOpen] = useState(false);
  return (
    <Tooltip delayDuration={HOVER_DELAY_MS} open={open && !disabled} onOpenChange={setOpen}>
      <TooltipTrigger asChild>{children}</TooltipTrigger>
      <TooltipContent
        side="right"
        align="start"
        data-testid="mod-tooltip"
        className="max-w-sm flex-col items-start gap-0.5"
      >
        <ModData mod={mod} stats={stats} />
      </TooltipContent>
    </Tooltip>
  );
}

function ModData({ mod, stats }: { mod: Mod; stats: FolderStats | undefined }) {
  const { t, i18n } = useTranslation();
  return (
    <>
      <p className="text-sm font-semibold">{mod.name}</p>
      {mod.summary && (
        <p data-testid="mod-tooltip-summary" className="opacity-80">
          {mod.summary}
        </p>
      )}
      {mod.authors.length > 0 && <p>{t("mods.details.by", { authors: mod.authors.join(", ") })}</p>}
      <p className="font-mono break-all">{mod.id.id}</p>
      {mod.version && <Line label={t("mods.tooltip.version")} value={mod.version} />}
      {stats && <Line label={t("mods.details.size")} value={formatBytes(stats.size)} />}
      {mod.supported_versions.length > 0 && (
        <Line label={t("mods.tooltip.supported")} value={mod.supported_versions.join(", ")} />
      )}
      {extraFields(mod.extra).map((field) => (
        <Line key={field.label} {...field} />
      ))}
      <Line label={t("mods.tooltip.path")} value={mod.path} />
      {stats?.modified != null && (
        <Line
          label={t("mods.tooltip.modified")}
          value={formatModified(stats.modified, i18n.language)}
        />
      )}
    </>
  );
}

function Line({ label, value }: { label: string; value: string }) {
  return (
    <p className="break-all">
      <span className="opacity-70">{label}:</span> {value}
    </p>
  );
}
