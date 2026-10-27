import { useCallback, useMemo, useRef, useState } from "react";
import { SquarePlus } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Virtuoso, type VirtuosoHandle } from "react-virtuoso";

import type { DividerActions } from "@/components/mods/DividerRow";
import { DraggableModList } from "@/components/mods/DraggableModList";
import { FilterBar } from "@/components/mods/FilterBar";
import { ModRow, type ToggleDirection } from "@/components/mods/ModRow";
import { SortControl } from "@/components/mods/SortControl";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useListKeys, type ListKeyActions } from "@/hooks/useListKeys";
import { SEARCH_ATTRIBUTE } from "@/lib/listFocus";
import { NO_FILTER, filterMods, isFiltering, sourcesOf } from "@/lib/modFilter";
import type { InactiveSort, StatsById } from "@/lib/modSort";
import type { TranslationNames } from "@/lib/translations";
import type { Divider, IssuesById, ModsById, NotesById } from "@/lib/types";
import { rowsOf, visibleRows, type ActiveRow } from "@/state/dividers";
import type { ListName, SelectMode } from "@/state/modListReducer";

/** The dividers of the active list and what can be done with them. */
export type DividerList = DividerActions & {
  items: Divider[];
  /** Ids of the dividers whose mods are hidden. */
  collapsed: ReadonlySet<string>;
  onAdd: () => void;
};

export type ModListPanelProps = {
  title: string;
  /** Which list this is; the active one shows each mod's load position. */
  list: ListName;
  ids: string[];
  mods: ModsById;
  /** The user's color, tags and comment per mod. */
  notes: NotesById;
  /** Set only for the active list, the one that has dividers. */
  dividers?: DividerList;
  issues: IssuesById;
  stats: StatsById | null;
  /** Installed translations of each mod; set only while the translation status is shown. */
  translations?: TranslationNames;
  /** The order of a list that can be sorted (the inactive one); shows the sort control. */
  sort?: InactiveSort;
  onSortChange?: (sort: InactiveSort) => void;
  /** Every selected mod, in either list. */
  selection: ReadonlySet<string>;
  toggle: ToggleDirection;
  /** `order` is the ids as shown, which a Shift+click range follows. */
  onSelect: (id: string, mode: SelectMode, order: string[]) => void;
  onToggle: (id: string) => void;
  /** What the keyboard does to the mods of this list. */
  keys: ListKeyActions;
};

export function ModListPanel(props: ModListPanelProps) {
  const { t } = useTranslation();
  const [filter, setFilter] = useState(NO_FILTER);
  const sources = useMemo(() => sourcesOf(props.mods), [props.mods]);
  const filtering = isFiltering(filter);
  const visible = useMemo(
    () => filterMods(props.ids, props.mods, props.issues, props.stats, filter, props.notes),
    [props.ids, props.mods, props.issues, props.stats, filter, props.notes],
  );
  const rows = useMemo(() => shownRows(props.ids, props.dividers), [props.ids, props.dividers]);
  const shown = useMemo(() => modIds(rows), [rows]);
  const order = filtering ? visible : shown;
  const virtuoso = useRef<VirtuosoHandle | null>(null);
  const attach = useCallback((handle: VirtuosoHandle | null) => {
    virtuoso.current = handle;
  }, []);
  const listKeys = useListKeys({
    ...props.keys,
    list: props.list,
    order,
    selection: props.selection,
    onSelect: props.onSelect,
    scrollTo: (id) =>
      virtuoso.current?.scrollIntoView({
        index: (filtering ? visible : rows.map((row) => row.id)).indexOf(id),
      }),
  });

  return (
    <section
      {...listKeys}
      className="flex min-h-0 w-full min-w-0 flex-1 flex-col outline-none"
      data-testid={`${props.list}-list`}
    >
      <header className="flex flex-wrap items-center gap-x-2 gap-y-1 border-b p-2">
        <h2 className="text-sm font-medium">{props.title}</h2>
        <span className="text-xs text-muted-foreground" data-testid="list-count">
          ({filtering ? `${visible.length} / ${props.ids.length}` : props.ids.length})
        </span>
        {props.sort && props.onSortChange && (
          <SortControl sort={props.sort} onChange={props.onSortChange} />
        )}
        {props.dividers && (
          <Button
            variant="ghost"
            size="xs"
            className="ml-auto"
            aria-label={t("mods.listPanel.addDividerLabel")}
            onClick={props.dividers.onAdd}
          >
            <SquarePlus /> {t("mods.listPanel.addDivider")}
          </Button>
        )}
        <Input
          value={filter.query}
          onChange={(e) => setFilter({ ...filter, query: e.target.value })}
          placeholder={t("mods.listPanel.search")}
          {...{ [SEARCH_ATTRIBUTE]: "" }}
          className={`${props.dividers ? "" : "ml-auto "}h-7 w-40 max-w-full`}
        />
      </header>
      <FilterBar sources={sources} filter={filter} onChange={setFilter} />
      {/* Dragging within a filtered view would be ambiguous, so filters disable it. */}
      {filtering ? (
        <Virtuoso
          ref={attach}
          className="flex-1"
          data={visible}
          itemContent={(_, id) => row(props, id, visible)}
        />
      ) : (
        <DraggableModList {...props} rows={rows} shown={shown} onHandle={attach} />
      )}
    </section>
  );
}

function row(props: ModListPanelProps, id: string, order: string[]) {
  return (
    <ModRow
      mod={props.mods[id]}
      position={props.list === "active" ? props.ids.indexOf(id) + 1 : undefined}
      issues={props.issues[id]}
      note={props.notes[id]}
      translations={props.translations?.[id]}
      selected={props.selection.has(id)}
      toggle={props.toggle}
      onSelect={(mode) => props.onSelect(id, mode, order)}
      onToggle={() => props.onToggle(id)}
    />
  );
}

/** The rows to show: for the active list, its dividers too, minus the mods a divider hides. */
function shownRows(ids: string[], dividers: DividerList | undefined): ActiveRow[] {
  if (!dividers) return ids.map((id) => ({ kind: "mod", id }));
  return visibleRows(rowsOf(ids, dividers.items), dividers.collapsed);
}

function modIds(rows: ActiveRow[]): string[] {
  return rows.flatMap((row) => (row.kind === "mod" ? [row.id] : []));
}
