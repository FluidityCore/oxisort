import { useMemo, useState } from "react";
import { Virtuoso } from "react-virtuoso";

import { ModRow, type ToggleDirection } from "@/components/mods/ModRow";
import { SortableModList } from "@/components/mods/SortableModList";
import { Input } from "@/components/ui/input";
import type { IssuesById, ModsById } from "@/lib/types";

export type ModListPanelProps = {
  title: string;
  ids: string[];
  mods: ModsById;
  issues: IssuesById;
  selected: string | null;
  toggle: ToggleDirection;
  onSelect: (id: string) => void;
  onToggle: (id: string) => void;
  /** When set, rows show their position and can be dragged to reorder. */
  onReorder?: (ids: string[]) => void;
};

export function ModListPanel(props: ModListPanelProps) {
  const [query, setQuery] = useState("");
  const visible = useMemo(
    () => filterMods(props.ids, props.mods, query),
    [props.ids, props.mods, query],
  );
  // Reordering a filtered view would be ambiguous, so search disables dragging.
  const sortable = props.onReorder && !query;

  return (
    <section
      className="flex min-h-0 flex-1 flex-col border-r"
      data-testid={`${props.title.toLowerCase()}-list`}
    >
      <header className="flex items-center gap-2 border-b p-2">
        <h2 className="text-sm font-medium">{props.title}</h2>
        <span className="text-xs text-muted-foreground">({props.ids.length})</span>
        <Input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search…"
          className="ml-auto h-7 w-40"
        />
      </header>
      {sortable && props.onReorder ? (
        <SortableModList {...props} onReorder={props.onReorder} />
      ) : (
        <Virtuoso className="flex-1" data={visible} itemContent={(_, id) => row(props, id)} />
      )}
    </section>
  );
}

function row(props: ModListPanelProps, id: string) {
  return (
    <ModRow
      mod={props.mods[id]}
      position={props.onReorder ? props.ids.indexOf(id) + 1 : undefined}
      issues={props.issues[id]}
      selected={props.selected === id}
      toggle={props.toggle}
      onSelect={() => props.onSelect(id)}
      onToggle={() => props.onToggle(id)}
    />
  );
}

function filterMods(ids: string[], mods: ModsById, query: string): string[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return ids;
  return ids.filter((id) => mods[id].name.toLowerCase().includes(needle) || id.includes(needle));
}
