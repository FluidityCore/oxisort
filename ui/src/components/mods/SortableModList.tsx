import {
  DndContext,
  PointerSensor,
  closestCenter,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";
import { SortableContext, arrayMove, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { Virtuoso } from "react-virtuoso";

import type { ModListPanelProps } from "@/components/mods/ModListPanel";
import { SortableModRow } from "@/components/mods/SortableModRow";

type SortableModListProps = ModListPanelProps & { onReorder: (ids: string[]) => void };

/** The active list: virtualized, numbered and reorderable by dragging. */
export function SortableModList(props: SortableModListProps) {
  // A small distance keeps plain clicks (select) from starting a drag.
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }));

  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return;
    const from = props.ids.indexOf(String(active.id));
    const to = props.ids.indexOf(String(over.id));
    props.onReorder(arrayMove(props.ids, from, to));
  };

  return (
    <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={onDragEnd}>
      <SortableContext items={props.ids} strategy={verticalListSortingStrategy}>
        <Virtuoso
          className="flex-1"
          data={props.ids}
          itemContent={(index, id) => (
            <SortableModRow
              mod={props.mods[id]}
              position={index + 1}
              issues={props.issues[id]}
              selected={props.selected === id}
              toggle={props.toggle}
              onSelect={() => props.onSelect(id)}
              onToggle={() => props.onToggle(id)}
            />
          )}
        />
      </SortableContext>
    </DndContext>
  );
}
