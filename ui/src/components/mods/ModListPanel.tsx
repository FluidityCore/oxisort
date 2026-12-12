import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { SquarePlus } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Virtuoso, type VirtuosoHandle } from "react-virtuoso";

import type { GameTerms } from "@/bindings";
import type { DividerActions } from "@/components/mods/DividerRow";
import { DraggableModList } from "@/components/mods/DraggableModList";
import { FilterBar } from "@/components/mods/FilterBar";
import { ModRow, type ToggleDirection } from "@/components/mods/ModRow";
import { SearchBox } from "@/components/mods/SearchBox";
import { SortControl } from "@/components/mods/SortControl";
import { Button } from "@/components/ui/button";
import { useListKeys, type ListKeyActions } from "@/hooks/useListKeys";
import { loadFilter, saveFilter } from "@/lib/filterPreference";
import { modIdLabel } from "@/lib/gameTerms";
import { saveMark } from "@/lib/lastSave";
import { filterMods, isFiltering, knowsTypes, NO_FILTER, sourcesOf, tagsOf } from "@/lib/modFilter";
import type { InactiveSort, StatsById } from "@/lib/modSort";
import { recentMark } from "@/lib/recentUpdates";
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
  /** The game whose mods these are; its filters are remembered apart from other games'. */
  gameId: string;
  /** How the game names a mod's id, for the sort and search menus. */
  terms: GameTerms;
  title: string;
  /** Which list this is; the active one shows each mod's load position. */
  list: ListName;
  ids: string[];
  mods: ModsById;
  /** The user's color, tags and comment per mod. */
  notes: NotesById;
  /** Ids of the mods of the latest save, when it is compared with the list. */
  lastSave?: ReadonlySet<string>;
  /** Narrows the list to these mods, as a filter would. */
  onlyIds?: ReadonlySet<string>;
  /** Set only for the active list, the one that has dividers. */
  dividers?: DividerList;
  issues: IssuesById;
  stats: StatsById | null;
  /** How many days back a mod counts as recently updated. */
  recentDays: number;
  /** Opens the Workshop changelog of a mod. */
  onChangelog: (id: string) => void;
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
  /** A line shown under the header, e.g. why the list can't be reordered. */
  note?: string;
};

export function ModListPanel(props: ModListPanelProps) {
  const { t } = useTranslation();
  const [stored, setFilter] = useState(() => loadFilter(props.gameId, props.list));
  useEffect(() => saveFilter(props.gameId, props.list, stored), [props.gameId, props.list, stored]);
  const sources = useMemo(() => sourcesOf(props.mods), [props.mods]);
  const tags = useMemo(() => tagsOf(props.notes), [props.notes]);
  const types = useMemo(() => knowsTypes(props.mods), [props.mods]);
  // Without a type filter on screen, a type chosen before can't hide mods.
  const filter = useMemo(
    () => (types ? stored : { ...stored, type: NO_FILTER.type }),
    [types, stored],
  );
  const filtering = isFiltering(filter) || props.onlyIds !== undefined;
  const visible = useMemo(
    () =>
      filterMods(
        props.ids,
        props.mods,
        props.issues,
        props.stats,
        filter,
        props.notes,
        undefined,
        props.recentDays,
      ).filter((id) => !props.onlyIds || props.onlyIds.has(id)),
    [
      props.ids,
      props.mods,
      props.issues,
      props.stats,
      filter,
      props.notes,
      props.recentDays,
      props.onlyIds,
    ],
  );
  const rows = useMemo(() => shownRows(props.ids, props.dividers), [props.ids, props.dividers]);
  const shown = useMemo(() => modIds(rows), [rows]);
  const matching = useMemo(() => new Set(visible), [visible]);
  // Dimming keeps every mod in the list; only matching mods stay at full strength.
  const listed = filter.hide ? visible : props.ids;
  const order = filtering ? listed : shown;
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
        index: (filtering ? listed : rows.map((row) => row.id)).indexOf(id),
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
          <SortControl
            sort={props.sort}
            idLabel={modIdLabel(props.terms, "sort")}
            onChange={props.onSortChange}
          />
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
        <SearchBox
          filter={filter}
          idLabel={modIdLabel(props.terms, "search")}
          onChange={setFilter}
          className={props.dividers ? "" : "ml-auto"}
        />
      </header>
      <FilterBar
        sources={sources}
        tags={tags}
        types={types}
        issues={props.issues}
        filter={filter}
        recentDays={props.recentDays}
        onChange={setFilter}
      />
      {props.note && (
        <p className="border-b px-2 py-1 text-xs text-muted-foreground">{props.note}</p>
      )}
      {/* Dragging within a filtered view would be ambiguous, so filters disable it. */}
      {filtering ? (
        <Virtuoso
          ref={attach}
          className="flex-1"
          data={listed}
          itemContent={(_, id) => row(props, id, listed, !matching.has(id))}
        />
      ) : (
        <DraggableModList {...props} rows={rows} shown={shown} onHandle={attach} />
      )}
    </section>
  );
}

function row(props: ModListPanelProps, id: string, order: string[], dimmed = false) {
  return (
    <ModRow
      mod={props.mods[id]}
      position={props.list === "active" ? props.ids.indexOf(id) + 1 : undefined}
      issues={props.issues[id]}
      note={props.notes[id]}
      saveMark={saveMark(props.list, id, props.lastSave)}
      recent={recentMark(props.stats?.[id], props.recentDays, () => props.onChangelog(id))}
      translations={props.translations?.[id]}
      selected={props.selection.has(id)}
      dimmed={dimmed}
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
