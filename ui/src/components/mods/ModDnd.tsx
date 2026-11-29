import { useState, type Dispatch, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import {
  DndContext,
  DragOverlay,
  PointerSensor,
  closestCenter,
  useSensor,
  useSensors,
  type DragEndEvent,
  type DragStartEvent,
} from "@dnd-kit/core";

import type { Divider } from "@/lib/types";
import { draggedRows, dropAction } from "@/state/dragDrop";
import type { ModListAction } from "@/state/modListReducer";

type ModDndProps = {
  active: string[];
  inactive: string[];
  dividers: Divider[];
  /** Every selected mod: dragging one of them drags them all. */
  selection: string[];
  dispatch: Dispatch<ModListAction>;
  /** Nothing can be dragged (the game decides the load order). */
  disabled?: boolean;
  children: ReactNode;
};

/** One drag context for both lists, so mods can be dragged between them. */
export function ModDnd(props: ModDndProps) {
  const { active, inactive, dividers, selection, dispatch, disabled, children } = props;
  const { t } = useTranslation();
  // How many mods the current drag carries; the overlay shows it when it is several.
  const [carrying, setCarrying] = useState(0);
  // A small distance keeps plain clicks (select) from starting a drag.
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }));
  const noSensors = useSensors();
  const lists = { active, inactive, dividers };

  const onDragStart = ({ active: dragged }: DragStartEvent) =>
    setCarrying(draggedRows(String(dragged.id), selection, lists).length);

  const onDragEnd = ({ active: dragged, over }: DragEndEvent) => {
    setCarrying(0);
    if (!over) return;
    const action = dropAction(String(dragged.id), String(over.id), lists, selection);
    if (action) dispatch(action);
  };

  return (
    <DndContext
      sensors={disabled ? noSensors : sensors}
      collisionDetection={closestCenter}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
      onDragCancel={() => setCarrying(0)}
    >
      {children}
      {/* Empty for a single row, which then follows the pointer by itself. */}
      <DragOverlay dropAnimation={null}>
        {carrying > 1 && (
          <div className="rounded-md border bg-primary px-3 py-1.5 text-sm text-primary-foreground shadow-md">
            {t("mods.dnd.carrying", { count: carrying })}
          </div>
        )}
      </DragOverlay>
    </DndContext>
  );
}
