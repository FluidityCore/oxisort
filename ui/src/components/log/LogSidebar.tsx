import { useMemo, type ReactNode } from "react";
import { useTranslation } from "react-i18next";

import type { LogFile } from "@/bindings";
import {
  LogComparison,
  LogToggle,
  ModErrorsPanel,
  type ModErrorsProps,
} from "@/components/log/LogAnalysisSidebar";
import type { useLogComparison } from "@/hooks/useLogComparison";
import type { useLogView } from "@/hooks/useLogView";
import { LOG_KINDS, type LogKind, type LogStats } from "@/lib/logLines";
import type { ModsById } from "@/lib/types";
import { cn } from "@/lib/utils";

const SELECT = "h-8 w-full rounded-md border bg-background px-2 text-sm";

type LogSidebarProps = {
  files: LogFile[];
  selected: string | null;
  onSelect: (name: string) => void;
  kind: LogKind;
  onKind: (kind: LogKind) => void;
  /** Lines per kind over the whole log, and how many lines it has in all. */
  stats: LogStats;
  total: number;
  mods: ModsById;
  modId: string;
  onMod: (id: string) => void;
  times: boolean;
  onTimes: () => void;
  grouped: boolean;
  onGrouped: () => void;
  errors: ModErrorsProps["errors"];
  onChangelog?: (id: string) => void;
  onWorkshop?: (id: string) => void;
  comparison: ReturnType<typeof useLogComparison>;
  onGoToMod?: (id: string) => void;
  comfort: Pick<ReturnType<typeof useLogView>, "preferences" | "filter">;
};

/** What the log shows: which file, which kinds of lines (with how many of each), which mod. */
export function LogSidebar(props: LogSidebarProps) {
  const { t } = useTranslation();
  return (
    <aside
      data-testid="log-sidebar"
      className="flex w-60 shrink-0 flex-col gap-5 overflow-y-auto border-r bg-muted/30 p-3"
    >
      {props.files.length > 0 && (
        <Group title={t("log.file")}>
          <LogPicker files={props.files} selected={props.selected} onSelect={props.onSelect} />
        </Group>
      )}
      <FilterControls {...props} />
      <ModControls {...props} />
      <Group title={t("log.view")}>
        <ViewControls {...props} />
      </Group>
      <Group title={t("log.compare")}>
        <LogComparison comparison={props.comparison} />
      </Group>
    </aside>
  );
}

function FilterControls(props: LogSidebarProps) {
  const { t } = useTranslation();
  return (
    <Group title={t("log.filter")}>
      <KindList kind={props.kind} onKind={props.onKind} stats={props.stats} total={props.total} />
      <LogToggle
        checked={props.comfort.filter.onlyBookmarks}
        onChange={() => props.comfort.filter.setOnlyBookmarks(!props.comfort.filter.onlyBookmarks)}
      >
        {t("log.onlyBookmarks")}
      </LogToggle>
      {props.comfort.filter.similar !== null && (
        <button
          type="button"
          className="text-left text-xs text-primary"
          onClick={() => props.comfort.filter.setSimilar(null)}
        >
          {t("log.clearSimilar")}
        </button>
      )}
    </Group>
  );
}

function ModControls(props: LogSidebarProps) {
  const { t } = useTranslation();
  return (
    <>
      <Group title={t("log.errorsByMod")}>
        <ModErrorsPanel
          errors={props.errors}
          selected={props.modId}
          onMod={props.onMod}
          onGoToMod={props.onGoToMod}
          onChangelog={props.onChangelog}
          onWorkshop={props.onWorkshop}
        />
      </Group>
      <Group title={t("log.mod")}>
        <ModPicker mods={props.mods} value={props.modId} onChange={props.onMod} />
      </Group>
    </>
  );
}

function ViewControls(
  props: Pick<LogSidebarProps, "times" | "onTimes" | "grouped" | "onGrouped" | "comfort">,
) {
  const { t } = useTranslation();
  return (
    <>
      <LogToggle checked={props.times} onChange={props.onTimes}>
        {t("log.times")}
      </LogToggle>
      <LogToggle checked={props.grouped} onChange={props.onGrouped}>
        {t("log.groupRepeated")}
      </LogToggle>
      <LogToggle
        checked={props.comfort.preferences.numbers.value}
        onChange={props.comfort.preferences.numbers.toggle}
      >
        {t("log.lineNumbers")}
      </LogToggle>
      <LogToggle
        checked={props.comfort.preferences.wrap.value}
        onChange={props.comfort.preferences.wrap.toggle}
      >
        {t("log.wrapLines")}
      </LogToggle>
    </>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-1.5">
      <h3 className="px-1 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
        {title}
      </h3>
      {children}
    </section>
  );
}

type KindListProps = Pick<LogSidebarProps, "kind" | "onKind" | "stats" | "total">;

/** Each kind of line as a choice that filters, with its count beside it. */
function KindList({ kind, onKind, stats, total }: KindListProps) {
  const { t } = useTranslation();
  return (
    <div role="radiogroup" aria-label={t("log.filter")} className="flex flex-col gap-0.5">
      {LOG_KINDS.map((value) => (
        <button
          key={value}
          type="button"
          role="radio"
          aria-checked={value === kind}
          data-testid={`log-stat-${value}`}
          onClick={() => onKind(value)}
          className={cn(
            "flex items-center justify-between gap-2 rounded-md px-2 py-1 text-left text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring",
            value === kind ? "bg-primary/15 font-medium text-foreground" : "hover:bg-muted",
          )}
        >
          <span className={cn("truncate", KIND_COLORS[value])}>{t(`log.kind.${value}`)}</span>
          <span className="text-xs text-muted-foreground tabular-nums">
            {value === "all" ? total : stats[value]}
          </span>
        </button>
      ))}
    </div>
  );
}

const KIND_COLORS: Record<LogKind, string> = {
  all: "",
  info: "",
  warning: "text-warning",
  error: "text-destructive",
  exception: "text-destructive",
  keyConflict: "",
  modProblem: "",
};

type LogPickerProps = Pick<LogSidebarProps, "files" | "selected" | "onSelect">;

function LogPicker({ files, selected, onSelect }: LogPickerProps) {
  const { t, i18n } = useTranslation();
  return (
    <select
      aria-label={t("log.file")}
      className={SELECT}
      value={selected ?? ""}
      onChange={(event) => onSelect(event.target.value)}
    >
      {files.map((file) => (
        <option key={file.name} value={file.name}>
          {file.crash ? `${t("log.crashFile")} · ` : ""}
          {file.name} · {new Date(file.modified * 1000).toLocaleString(i18n.language)}
        </option>
      ))}
    </select>
  );
}

type ModPickerProps = { mods: ModsById; value: string; onChange: (id: string) => void };

/** Narrows the log to the lines that mention one mod. */
function ModPicker({ mods, value, onChange }: ModPickerProps) {
  const { t } = useTranslation();
  const sorted = useMemo(
    () => Object.values(mods).sort((a, b) => a.name.localeCompare(b.name)),
    [mods],
  );
  return (
    <select
      aria-label={t("log.mod")}
      className={SELECT}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    >
      <option value="">{t("log.allMods")}</option>
      {value.startsWith("label:") && <option value={value}>{value.slice(6)}</option>}
      {sorted.map((mod) => (
        <option key={mod.id.id} value={mod.id.id}>
          {mod.name}
        </option>
      ))}
    </select>
  );
}
