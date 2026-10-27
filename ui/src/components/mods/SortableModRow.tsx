import { useSortable } from "@dnd-kit/sortable";

import { ModRow, type ModRowProps } from "@/components/mods/ModRow";

/** A `ModRow` that can be dragged to reorder its list. */
export function SortableModRow(props: Omit<ModRowProps, "rowRef" | "rowProps">) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging, isOver, active } =
    useSortable({ id: props.mod.id.id });
  const style = {
    transform: transform ? `translate3d(0, ${transform.y}px, 0)` : undefined,
    transition,
    opacity: isDragging ? 0.6 : undefined,
  };
  // Lets e2e tests see which row dnd-kit currently targets.
  const over = { "data-over": isOver };
  return (
    <ModRow
      {...props}
      tooltipDisabled={active !== null}
      rowRef={setNodeRef}
      rowProps={{ ...attributes, ...listeners, ...over, style }}
    />
  );
}
