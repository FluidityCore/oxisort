import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import type { useLogComparison } from "@/hooks/useLogComparison";
import type { UpdatedModErrors } from "@/lib/logAttribution";
import { cn } from "@/lib/utils";

export type ModErrorsProps = {
  errors: UpdatedModErrors[];
  selected: string;
  onMod: (id: string) => void;
  onGoToMod?: (id: string) => void;
  onChangelog?: (id: string) => void;
  onWorkshop?: (id: string) => void;
};

export function ModErrorsPanel(props: ModErrorsProps) {
  const { t } = useTranslation();
  const [more, setMore] = useState(false);
  const visible = more ? props.errors : props.errors.slice(0, 10);
  return (
    <>
      {props.errors.length === 0 && (
        <p className="px-1 text-xs text-muted-foreground">{t("log.noModErrors")}</p>
      )}
      {visible.map((mod) => (
        <ModError key={mod.id} mod={mod} {...props} />
      ))}
      {props.errors.length > 10 && (
        <Button variant="ghost" size="sm" onClick={() => setMore(!more)}>
          {t(more ? "log.showLess" : "log.showMore")}
        </Button>
      )}
    </>
  );
}

type ModErrorProps = ModErrorsProps & { mod: UpdatedModErrors };

function ModError(props: ModErrorProps) {
  const { mod, selected, onMod } = props;
  return (
    <div
      data-testid="log-mod-error"
      data-suspect={mod.update ? "true" : undefined}
      className={cn(
        "flex min-w-0 flex-col",
        mod.update && "rounded border border-warning/50 bg-warning/10",
      )}
    >
      <button
        type="button"
        aria-pressed={selected === mod.id}
        onClick={() => onMod(mod.id)}
        className={cn(
          "flex items-center justify-between gap-2 rounded px-2 py-1 text-left text-sm hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring",
          selected === mod.id && "bg-primary/15",
        )}
      >
        <span className="truncate">{mod.name}</span>
        <span className="text-xs text-destructive tabular-nums">{mod.errors}</span>
      </button>
      <ModUpdateInfo mod={mod} />
      <ModErrorActions {...props} />
    </div>
  );
}

function ModUpdateInfo({ mod }: { mod: UpdatedModErrors }) {
  const { t } = useTranslation();
  if (!mod.update) return null;
  return (
    <div className="px-2 py-1 text-xs text-warning">
      <p className="font-semibold">{t("log.suspect")}</p>
      <p>{t("log.updatedAgo", { count: mod.update.daysAgo })}</p>
      {mod.update.afterLastSave && <p>{t("log.updatedAfterSave")}</p>}
    </div>
  );
}

function ModErrorActions({ mod, selected, onGoToMod, onChangelog, onWorkshop }: ModErrorProps) {
  const { t } = useTranslation();
  if (!mod.installed || (!mod.update && selected !== mod.id)) return null;
  return (
    <div className="flex flex-col items-start [&>button]:h-auto [&>button]:max-w-full [&>button]:text-left [&>button]:whitespace-normal">
      {mod.update?.workshop && onChangelog && (
        <Button size="sm" variant="ghost" onClick={() => onChangelog(mod.id)}>
          {t("log.openChangelog")}
        </Button>
      )}
      {mod.update?.workshop && onWorkshop && (
        <Button size="sm" variant="ghost" onClick={() => onWorkshop(mod.id)}>
          {t("log.openWorkshop")}
        </Button>
      )}
      {onGoToMod && (
        <Button size="sm" variant="ghost" onClick={() => onGoToMod(mod.id)}>
          {t("log.goToMod")}
        </Button>
      )}
    </div>
  );
}

export function LogToggle({
  checked,
  onChange,
  children,
  disabled,
}: {
  checked: boolean;
  onChange: () => void;
  children: React.ReactNode;
  disabled?: boolean;
}) {
  return (
    <label className={cn("flex items-start gap-2 text-sm", disabled && "text-muted-foreground")}>
      <Checkbox
        className="mt-0.5"
        checked={checked}
        onCheckedChange={onChange}
        disabled={disabled}
      />
      <span className="min-w-0 break-words">{children}</span>
    </label>
  );
}

export function LogComparison({ comparison }: { comparison: ReturnType<typeof useLogComparison> }) {
  const { t } = useTranslation();
  if (!comparison.name)
    return <p className="px-1 text-xs text-muted-foreground">{t("log.noPrevious")}</p>;
  return (
    <>
      <LogToggle
        checked={comparison.enabled}
        onChange={() => comparison.setEnabled(!comparison.enabled)}
      >
        {t("log.compareWith", { file: comparison.name })}
      </LogToggle>
      <LogToggle
        checked={comparison.onlyNew}
        disabled={!comparison.previous}
        onChange={() => comparison.setOnlyNew(!comparison.onlyNew)}
      >
        {t("log.onlyNew")}
      </LogToggle>
      {comparison.loading && (
        <p role="status" className="text-xs text-muted-foreground">
          {t("log.loading")}
        </p>
      )}
      {comparison.error && (
        <p role="alert" className="break-words text-xs text-destructive">
          {comparison.error}
        </p>
      )}
    </>
  );
}
