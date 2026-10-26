import { useMemo, useState } from "react";
import { Virtuoso } from "react-virtuoso";

import { DraggableModList } from "@/components/mods/DraggableModList";
import { FilterBar } from "@/components/mods/FilterBar";
import { ModRow, type ToggleDirection } from "@/components/mods/ModRow";
import { SortControl } from "@/components/mods/SortControl";
import { Input } from "@/components/ui/input";
import { NO_FILTER, filterMods, isFiltering, sourcesOf } from "@/lib/modFilter";
import type { InactiveSort, StatsById } from "@/lib/modSort";
import type { TranslationNames } from "@/lib/translations";
import type { IssuesById, ModsById } from "@/lib/types";
import type { ListName, SelectMode } from "@/state/modListReducer";

export type ModListPanelProps = {
  title: string;
  /** Which list this is; the active one shows each mod's load position. */
  list: ListName;
  ids: string[];
  mods: ModsById;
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
};

export function ModListPanel(props: ModListPanelProps) {
  const [filter, setFilter] = useState(NO_FILTER);
  const sources = useMemo(() => sourcesOf(props.mods), [props.mods]);
  const filtering = isFiltering(filter);
  const visible = useMemo(
    () => filterMods(props.ids, props.mods, props.issues, props.stats, filter),
    [props.ids, props.mods, props.issues, props.stats, filter],
  );

  return (
    <section className="flex min-h-0 flex-1 flex-col border-r" data-testid={`${props.list}-list`}>
      <header className="flex items-center gap-2 border-b p-2">
        <h2 className="text-sm font-medium">{props.title}</h2>
        <span className="text-xs text-muted-foreground" data-testid="list-count">
          ({filtering ? `${visible.length} / ${props.ids.length}` : props.ids.length})
        </span>
        {props.sort && props.onSortChange && (
          <SortControl sort={props.sort} onChange={props.onSortChange} />
        )}
        <Input
          value={filter.query}
          onChange={(e) => setFilter({ ...filter, query: e.target.value })}
          placeholder="Search…"
          className="ml-auto h-7 w-40"
        />
      </header>
      <FilterBar sources={sources} filter={filter} onChange={setFilter} />
      {/* Dragging within a filtered view would be ambiguous, so filters disable it. */}
      {filtering ? (
        <Virtuoso
          className="flex-1"
          data={visible}
          itemContent={(_, id) => row(props, id, visible)}
        />
      ) : (
        <DraggableModList {...props} />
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
      translations={props.translations?.[id]}
      selected={props.selection.has(id)}
      toggle={props.toggle}
      onSelect={(mode) => props.onSelect(id, mode, order)}
      onToggle={() => props.onToggle(id)}
    />
  );
}
