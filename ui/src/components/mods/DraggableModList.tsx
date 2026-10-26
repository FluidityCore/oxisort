import { useDroppable } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { Virtuoso } from "react-virtuoso";

import type { ModListPanelProps } from "@/components/mods/ModListPanel";
import { SortableModRow } from "@/components/mods/SortableModRow";
import { dropZoneId } from "@/state/dragDrop";

/**
 * A virtualized list whose rows can be dragged within it or to the other
 * list. Needs a `ModDnd` ancestor. The whole list area accepts drops, so an
 * empty list is still a target.
 */
export function DraggableModList(props: ModListPanelProps) {
  const { setNodeRef, isOver } = useDroppable({ id: dropZoneId(props.list) });
  const numbered = props.list === "active";

  return (
    <SortableContext id={props.list} items={props.ids} strategy={verticalListSortingStrategy}>
      <div
        ref={setNodeRef}
        data-over={isOver}
        className="flex flex-1 flex-col data-[over=true]:bg-muted/40"
      >
        <Virtuoso
          className="flex-1"
          data={props.ids}
          itemContent={(index, id) => (
            <SortableModRow
              mod={props.mods[id]}
              position={numbered ? index + 1 : undefined}
              issues={props.issues[id]}
              translations={props.translations?.[id]}
              selected={props.selection.has(id)}
              toggle={props.toggle}
              onSelect={(mode) => props.onSelect(id, mode, props.ids)}
              onToggle={() => props.onToggle(id)}
            />
          )}
        />
      </div>
    </SortableContext>
  );
}
