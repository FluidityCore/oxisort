import { ChevronDown, ChevronRight, Info } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import type { LogRow } from "@/lib/logRows";
import type { MatchRange } from "@/lib/logSearch";
import { cn } from "@/lib/utils";

const LINE_STYLES = {
  error: "bg-destructive/15 text-destructive",
  warning: "bg-warning/15 text-warning",
  info: "",
};
type Props = {
  row: LogRow;
  current: boolean;
  times: boolean;
  numbers: boolean;
  wrap: boolean;
  ranges: MatchRange[] | undefined;
  onTrace: (key: string) => void;
  onGroup: (id: number) => void;
};

export function LogEntryRow({
  row,
  current,
  times,
  numbers,
  wrap,
  ranges,
  onTrace,
  onGroup,
}: Props) {
  return (
    <div
      data-testid="log-line"
      data-level={row.line.level === "info" ? undefined : row.line.level}
      data-current={current || undefined}
      className={cn(
        "flex items-start gap-2 px-3 pr-6 font-mono text-xs",
        LINE_STYLES[row.line.level],
        current && "ring-1 ring-ring ring-inset",
      )}
    >
      {numbers && (
        <span className="w-[6ch] shrink-0 text-right text-muted-foreground tabular-nums">
          {row.number}
        </span>
      )}
      {times && (
        <span
          data-testid="log-line-time"
          className="w-[8ch] shrink-0 text-muted-foreground tabular-nums"
        >
          {row.line.time ?? ""}
        </span>
      )}
      <EntryText row={row} onTrace={onTrace} onGroup={onGroup} wrap={wrap} ranges={ranges} />
    </div>
  );
}

function EntryText({
  row,
  onTrace,
  onGroup,
  wrap,
  ranges,
}: Pick<Props, "row" | "onTrace" | "onGroup" | "wrap" | "ranges">) {
  const { t } = useTranslation();
  return (
    <div className={cn("min-w-0 flex-1", row.depth > 0 && "pl-4")}>
      <span className={wrap ? "break-all whitespace-pre-wrap" : "whitespace-pre"}>
        <HighlightedText text={row.line.text} ranges={ranges} />
      </span>{" "}
      {row.isNew && (
        <span className="rounded bg-primary/15 px-1 font-sans text-primary">{t("log.new")}</span>
      )}
      {row.repeat > 1 && (
        <FoldButton
          open={row.groupOpen}
          label={t("log.occurrences", { total: row.repeat })}
          onClick={() => onGroup(row.entryId)}
        >
          ×{row.repeat}
        </FoldButton>
      )}
      {row.traceSize > 0 && (
        <FoldButton
          open={row.traceOpen}
          label={t("log.traceLines", { total: row.traceSize })}
          onClick={() => onTrace(row.traceKey)}
        >
          {t("log.traceLines", { total: row.traceSize })}
        </FoldButton>
      )}
      <KnownIssues ids={row.line.knownIssues} />
    </div>
  );
}

function HighlightedText({ text, ranges }: { text: string; ranges: MatchRange[] | undefined }) {
  if (!ranges?.length) return text || " ";
  const parts: React.ReactNode[] = [];
  let end = 0;
  for (const range of ranges) {
    parts.push(text.slice(end, range.start));
    parts.push(
      <mark key={`${range.start}:${range.end}`} className="rounded bg-primary/25 text-inherit">
        {text.slice(range.start, range.end)}
      </mark>,
    );
    end = range.end;
  }
  parts.push(text.slice(end));
  return parts;
}

function FoldButton({
  open,
  label,
  onClick,
  children,
}: {
  open: boolean;
  label: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  const Icon = open ? ChevronDown : ChevronRight;
  return (
    <button
      type="button"
      aria-expanded={open}
      aria-label={label}
      onClick={onClick}
      className="ml-2 inline-flex items-center gap-1 rounded px-1 text-muted-foreground hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring"
    >
      <Icon className="size-3" />
      {children}
    </button>
  );
}

function KnownIssues({ ids }: { ids: string[] }) {
  const { t, i18n } = useTranslation();
  return ids.map((id) => {
    const title = `log.known.${id}.title`;
    const hint = `log.known.${id}.hint`;
    if (!i18n.exists(title) || !i18n.exists(hint)) return null;
    return (
      <Popover key={id}>
        <PopoverTrigger asChild>
          <button
            type="button"
            aria-label={t(title, { defaultValue: "" })}
            className="ml-2 inline-flex rounded text-primary focus-visible:ring-2 focus-visible:ring-ring"
          >
            <Info className="size-3.5" />
          </button>
        </PopoverTrigger>
        <PopoverContent className="font-sans text-sm">
          <p className="mb-1 font-semibold">{t(title, { defaultValue: "" })}</p>
          <p>{t(hint, { defaultValue: "" })}</p>
        </PopoverContent>
      </Popover>
    );
  });
}
