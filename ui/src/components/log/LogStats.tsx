import { useTranslation } from "react-i18next";

import { LOG_KINDS, type LogKind, type LogStats } from "@/lib/logLines";

const COUNTED = LOG_KINDS.filter((kind): kind is Exclude<LogKind, "all"> => kind !== "all");

/** How many lines of each kind the log has, counted over the whole log. */
export function LogStatsBar({ stats }: { stats: LogStats }) {
  const { t } = useTranslation();
  return (
    <dl
      className="flex flex-wrap gap-x-4 gap-y-1 border-b px-3 py-1 text-xs text-muted-foreground"
      data-testid="log-stats"
    >
      {COUNTED.map((kind) => (
        <div key={kind} className="flex gap-1" data-testid={`log-stat-${kind}`}>
          <dt>{t(`log.kind.${kind}`)}</dt>
          <dd className="font-medium text-foreground tabular-nums">{stats[kind]}</dd>
        </div>
      ))}
    </dl>
  );
}
