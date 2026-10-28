import { useTranslation } from "react-i18next";

import { compareSnapshots } from "@/lib/history";
import type { ModsById } from "@/lib/types";

type SnapshotCompareProps = {
  /** The older list and the newer one, as they were saved. */
  from: string[];
  to: string[];
  /** The current scan: it says which mods are installed now. */
  mods: ModsById;
  title: string;
};

/** What changed between two saved lists: added, removed and reordered mods. */
export function SnapshotCompare({ from, to, mods, title }: SnapshotCompareProps) {
  const { t } = useTranslation();
  const diff = compareSnapshots(from, to, mods);
  const same = diff.added.length + diff.removed.length + diff.reordered.length === 0;
  return (
    <section
      className="flex max-h-60 flex-col gap-2 overflow-y-auto rounded-lg border p-3 text-sm"
      aria-label={t("history.compare.label")}
      data-testid="history-compare"
    >
      <h3 className="font-medium">{title}</h3>
      {same ? (
        <p className="text-muted-foreground">{t("history.compare.same")}</p>
      ) : (
        <>
          <p className="text-xs text-muted-foreground" data-testid="history-compare-installed">
            {t("history.compare.installed", {
              installed: diff.installed.length,
              uninstalled: diff.uninstalled.length,
            })}
          </p>
          <DiffGroup name="added" ids={diff.added} mods={mods} />
          <DiffGroup name="removed" ids={diff.removed} mods={mods} />
          <DiffGroup name="reordered" ids={diff.reordered} mods={mods} />
        </>
      )}
    </section>
  );
}

type DiffGroupProps = { name: "added" | "removed" | "reordered"; ids: string[]; mods: ModsById };

function DiffGroup({ name, ids, mods }: DiffGroupProps) {
  const { t } = useTranslation();
  if (ids.length === 0) return null;
  return (
    <div data-testid={`history-${name}`}>
      <h4 className="text-xs font-medium">{t(`history.compare.${name}`, { count: ids.length })}</h4>
      <ul className="text-muted-foreground">
        {ids.map((id) => (
          <li key={id} data-testid="history-diff-mod">
            {mods[id]?.name ?? id}
            {id in mods ? "" : ` (${t("history.compare.notInstalled")})`}
          </li>
        ))}
      </ul>
    </div>
  );
}
