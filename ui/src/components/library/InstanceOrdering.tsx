import { useState, type ReactNode } from "react";
import {
  DndContext,
  KeyboardSensor,
  PointerSensor,
  closestCenter,
  useSensor,
  useSensors,
  type DragEndEvent,
} from "@dnd-kit/core";
import {
  SortableContext,
  arrayMove,
  rectSortingStrategy,
  sortableKeyboardCoordinates,
} from "@dnd-kit/sortable";
import { useTranslation } from "react-i18next";
import type { InstanceSummary_Serialize } from "@/bindings";

type OrderProps = {
  instances: InstanceSummary_Serialize[];
  disabled: boolean;
  onReorder: (keys: string[]) => Promise<boolean>;
  children: (busy: boolean) => ReactNode;
};

export function InstanceOrdering({ instances, onReorder, children, disabled }: OrderProps) {
  const { t } = useTranslation();
  const [busy, setBusy] = useState(false);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 4 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  const keys = instances.map((instance) => instance.key);
  const finish = async ({ active, over }: DragEndEvent) => {
    if (disabled || busy || !over || active.id === over.id) return;
    setBusy(true);
    try {
      await onReorder(
        arrayMove(keys, keys.indexOf(String(active.id)), keys.indexOf(String(over.id))),
      );
    } finally {
      setBusy(false);
    }
  };
  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      onDragEnd={(event) => void finish(event)}
      accessibility={useOrderAccessibility(instances)}
    >
      <SortableContext items={keys} strategy={rectSortingStrategy}>
        <div aria-label={t("instances.reorder.list")} aria-busy={busy}>
          {children(busy)}
        </div>
      </SortableContext>
    </DndContext>
  );
}

function useOrderAccessibility(instances: InstanceSummary_Serialize[]) {
  const { t } = useTranslation();
  const nameOf = (id: string | number) => {
    const instance = instances.find((item) => item.key === id);
    return instance?.is_default ? t("instances.default") : instance?.name;
  };
  return {
    screenReaderInstructions: { draggable: t("instances.reorder.instructions") },
    announcements: {
      onDragStart: ({ active }: { active: { id: string | number } }) =>
        t("instances.reorder.started", { name: nameOf(active.id) }),
      onDragOver: ({ over }: { over: { id: string | number } | null }) =>
        over
          ? t("instances.reorder.position", {
              position: instances.findIndex((item) => item.key === over.id) + 1,
              count: instances.length,
            })
          : undefined,
      onDragEnd: () => t("instances.reorder.finished"),
      onDragCancel: () => t("instances.reorder.cancelled"),
    },
  };
}
