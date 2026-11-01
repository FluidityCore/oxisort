import { ExternalLink } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import type { WorkshopAcf } from "@/hooks/useWorkshopAcf";
import { ACF_COLUMNS, type AcfEntry, type CellFormat, cellText, rowKey } from "@/lib/workshopAcf";

type AcfTableProps = { acf: WorkshopAcf; format: CellFormat };

/** The entries as a table, with a search box under each column title. */
export function AcfTable({ acf, format }: AcfTableProps) {
  const { t } = useTranslation();
  const allSelected =
    acf.visible.length > 0 && acf.visible.every((entry) => acf.selected.has(rowKey(entry)));
  return (
    <div className="min-h-0 flex-1 overflow-auto rounded-md border">
      <table className="w-full text-left text-sm" data-testid="acf-table">
        <thead className="sticky top-0 z-10 bg-background">
          <tr>
            <th className="w-8 px-2 pt-2 align-top">
              <Checkbox
                checked={allSelected}
                onCheckedChange={acf.toggleAll}
                aria-label={t("acf.selectAll")}
                data-testid="acf-select-all"
              />
            </th>
            {ACF_COLUMNS.map((column) => (
              <th key={column} className="px-2 pt-2 align-top font-medium">
                <label className="flex flex-col gap-1">
                  {t(`acf.column.${column}`)}
                  <Input
                    value={acf.filters[column] ?? ""}
                    onChange={(event) => acf.setFilter(column, event.target.value)}
                    placeholder={t("acf.search")}
                    aria-label={t("acf.searchColumn", { column: t(`acf.column.${column}`) })}
                    data-testid={`acf-filter-${column}`}
                  />
                </label>
              </th>
            ))}
            <th className="w-10" />
          </tr>
        </thead>
        <tbody>
          {acf.visible.map((entry) => (
            <AcfRow key={rowKey(entry)} entry={entry} acf={acf} format={format} />
          ))}
        </tbody>
      </table>
      {acf.visible.length === 0 && (
        <p className="p-4 text-sm text-muted-foreground" data-testid="acf-empty">
          {acf.loading ? t("acf.loading") : t("acf.empty")}
        </p>
      )}
    </div>
  );
}

type AcfRowProps = { entry: AcfEntry; acf: WorkshopAcf; format: CellFormat };

function AcfRow({ entry, acf, format }: AcfRowProps) {
  const { t } = useTranslation();
  return (
    <tr
      className="border-t"
      data-testid="acf-row"
      data-workshop-id={entry.workshop_id}
      data-source={entry.source}
    >
      <td className="px-2 py-1.5">
        <Checkbox
          checked={acf.selected.has(rowKey(entry))}
          onCheckedChange={() => acf.toggle(entry)}
          aria-label={t("acf.selectRow", { id: entry.workshop_id })}
        />
      </td>
      {ACF_COLUMNS.map((column) => (
        <td key={column} className="px-2 py-1.5" data-column={column}>
          {cellText(entry, column, format)}
        </td>
      ))}
      <td className="px-1 py-1.5">
        <Button
          variant="ghost"
          size="icon-sm"
          title={t("acf.openPage")}
          aria-label={t("acf.openPageOf", { id: entry.workshop_id })}
          onClick={() => void acf.openPage(entry)}
        >
          <ExternalLink />
        </Button>
      </td>
    </tr>
  );
}
