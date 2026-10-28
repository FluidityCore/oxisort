import { t } from "i18next";
import { useCallback, useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ScanResult } from "@/lib/types";
import {
  type AcfEntry,
  type AcfColumn,
  type AcfFilters,
  type CellFormat,
  filterEntries,
  removable,
  rowKey,
} from "@/lib/workshopAcf";

export type WorkshopAcf = {
  /** Entries matching the column searches. */
  visible: AcfEntry[];
  total: number;
  loading: boolean;
  filters: AcfFilters;
  setFilter: (column: AcfColumn, text: string) => void;
  selected: Set<string>;
  toggle: (entry: AcfEntry) => void;
  /** Selects every visible entry, or clears the selection if they all are. */
  toggleAll: () => void;
  /** Installed mods of the selected entries, by how they are removed. */
  selection: ReturnType<typeof removable>;
  openPage: (entry: AcfEntry) => Promise<void>;
  exportCsv: () => Promise<void>;
};

/** The Steam and SteamCMD `.acf` entries of a game, listed again after every scan while `open`. */
export function useWorkshopAcf(
  gameId: string,
  scan: ScanResult | null,
  open: boolean,
  format: CellFormat,
): WorkshopAcf {
  // `null` until the first list arrives.
  const [loaded, setLoaded] = useState<AcfEntry[] | null>(null);
  const [filters, setFilters] = useState<AcfFilters>({});
  const [selected, setSelected] = useState<Set<string>>(new Set());

  useEffect(() => {
    if (!open || !scan) return;
    let current = true;
    void commands.listWorkshopAcf(gameId).then((result) => {
      if (!current) return;
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return;
      }
      const keys = new Set(result.data.map(rowKey));
      setLoaded(result.data);
      setSelected((previous) => new Set([...previous].filter((key) => keys.has(key))));
    });
    return () => {
      current = false;
    };
  }, [open, gameId, scan]);

  const entries = useMemo(() => loaded ?? [], [loaded]);
  const visible = useMemo(
    () => filterEntries(entries, filters, format),
    [entries, filters, format],
  );
  const selection = useMemo(
    () => removable(entries.filter((entry) => selected.has(rowKey(entry)))),
    [entries, selected],
  );

  const toggle = useCallback((entry: AcfEntry) => {
    setSelected((previous) => {
      const next = new Set(previous);
      const key = rowKey(entry);
      if (!next.delete(key)) next.add(key);
      return next;
    });
  }, []);
  const toggleAll = () => {
    const keys = visible.map(rowKey);
    const all = keys.length > 0 && keys.every((key) => selected.has(key));
    setSelected(all ? new Set() : new Set(keys));
  };
  const setFilter = (column: AcfColumn, text: string) =>
    setFilters((previous) => ({ ...previous, [column]: text }));

  const openPage = async (entry: AcfEntry) => {
    const result = await commands.openWorkshopItem(gameId, entry.workshop_id);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  const exportCsv = async () => {
    const result = await commands.exportWorkshopAcf(visible);
    if (result.status === "error") toast.error(describeError(result.error));
    else if (result.data)
      toast.success(t("acf.exported", { count: visible.length, path: result.data }));
  };

  return {
    visible,
    total: entries.length,
    loading: loaded === null,
    filters,
    setFilter,
    selected,
    toggle,
    toggleAll,
    selection,
    openPage,
    exportCsv,
  };
}
