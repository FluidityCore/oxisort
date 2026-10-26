import type { Dispatch, ReactNode } from "react";
import {
  DndContext,
  PointerSensor,
  closestCenter,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";

import type { Divider } from "@/lib/types";
import { dropAction } from "@/state/dragDrop";
import type { ModListAction } from "@/state/modListReducer";

type ModDndProps = {
  active: string[];
  inactive: string[];
  dividers: Divider[];
  dispatch: Dispatch<ModListAction>;
  children: ReactNode;
};

/** One drag context for both lists, so mods can be dragged between them. */
export function ModDnd({ active, inactive, dividers, dispatch, children }: ModDndProps) {
  // A small distance keeps plain clicks (select) from starting a drag.
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }));

  const onDragEnd = ({ active: dragged, over }: DragEndEvent) => {
    if (!over) return;
    const action = dropAction(String(dragged.id), String(over.id), { active, inactive, dividers });
    if (action) dispatch(action);
  };

  return (
    <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={onDragEnd}>
      {children}
    </DndContext>
  );
}
