import { useDroppable } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { Virtuoso, type VirtuosoHandle } from "react-virtuoso";

import { SortableDividerRow } from "@/components/mods/SortableDividerRow";
import type { ModListPanelProps } from "@/components/mods/ModListPanel";
import { SortableModRow } from "@/components/mods/SortableModRow";
import { saveMark } from "@/lib/lastSave";
import { recentMark } from "@/lib/recentUpdates";
import { dropZoneId } from "@/state/dragDrop";
import type { ActiveRow } from "@/state/dividers";

type DraggableModListProps = ModListPanelProps & {
  /** What the list shows, top to bottom: mods, and dividers in the active list. */
  rows: ActiveRow[];
  /** The ids of the mods shown, which a Shift+click range follows. */
  shown: string[];
  /** Receives the handle of the list, to scroll it. */
  onHandle?: (handle: VirtuosoHandle | null) => void;
};

/**
 * A virtualized list whose rows can be dragged within it or to the other
 * list. Needs a `ModDnd` ancestor. The whole list area accepts drops, so an
 * empty list is still a target.
 */
export function DraggableModList({ onHandle, ...props }: DraggableModListProps) {
  const { setNodeRef, isOver } = useDroppable({ id: dropZoneId(props.list) });
  const positions = props.list === "active" ? positionsOf(props.ids) : null;
  const { dividers } = props;
  const dividersById = new Map(dividers?.items.map((divider) => [divider.id, divider]));

  return (
    <SortableContext
      id={props.list}
      items={props.rows.map((row) => row.id)}
      strategy={verticalListSortingStrategy}
    >
      <div
        ref={setNodeRef}
        data-over={isOver}
        className="flex flex-1 flex-col data-[over=true]:bg-muted/40"
      >
        <Virtuoso
          ref={onHandle}
          className="flex-1"
          data={props.rows}
          itemContent={(_, row) => {
            const divider = dividersById.get(row.id);
            if (row.kind === "divider" && divider && dividers) {
              return (
                <SortableDividerRow
                  divider={divider}
                  collapsed={dividers.collapsed.has(divider.id)}
                  onRename={dividers.onRename}
                  onRemove={dividers.onRemove}
                  onToggle={dividers.onToggle}
                />
              );
            }
            return (
              <SortableModRow
                mod={props.mods[row.id]}
                position={positions?.get(row.id)}
                issues={props.issues[row.id]}
                note={props.notes[row.id]}
                saveMark={saveMark(props.list, row.id, props.lastSave)}
                recent={recentMark(props.stats?.[row.id], props.recentDays, () =>
                  props.onChangelog(row.id),
                )}
                translations={props.translations?.[row.id]}
                stats={props.stats?.[row.id]}
                selected={props.selection.has(row.id)}
                toggle={props.toggle}
                onSelect={(mode) => props.onSelect(row.id, mode, props.shown)}
                onToggle={() => props.onToggle(row.id)}
              />
            );
          }}
        />
      </div>
    </SortableContext>
  );
}

/** Load position of each mod, from 1. */
function positionsOf(ids: string[]): Map<string, number> {
  return new Map(ids.map((id, index) => [id, index + 1]));
}
