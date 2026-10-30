import { t } from "i18next";
import { toast } from "sonner";

import type { useLogView } from "@/hooks/useLogView";
import type { LogRow } from "@/lib/logRows";

export function useLogEntryActions(view: ReturnType<typeof useLogView>, row: LogRow) {
  const entry = view.byId.get(row.entryId);
  const copy = async (trace: boolean) => {
    const occurrence = entry?.occurrences.find(
      ({ number, lines }) => row.number >= number && row.number < number + lines.length,
    );
    const text =
      trace && occurrence ? occurrence.lines.map((line) => line.text).join("\n") : row.line.text;
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      toast.error(t("app.clipboard.failed"));
    }
  };
  const search = () => {
    view.filter.setRegex(false);
    view.filter.setSearch(row.line.text);
  };
  return {
    copy,
    search,
    modId: entry?.modIds[0],
    similar: () => entry && view.filter.setSimilar(entry.normalized),
  };
}
