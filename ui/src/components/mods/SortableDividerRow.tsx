import { useSortable } from "@dnd-kit/sortable";

import { DividerRow, type DividerRowProps } from "@/components/mods/DividerRow";

/** A `DividerRow` that can be dragged like a mod. */
export function SortableDividerRow(props: Omit<DividerRowProps, "rowRef" | "rowProps">) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging, isOver } =
    useSortable({ id: props.divider.id });
  const style = {
    transform: transform ? `translate3d(0, ${transform.y}px, 0)` : undefined,
    transition,
    opacity: isDragging ? 0.6 : undefined,
  };
  // Lets e2e tests see which row dnd-kit currently targets.
  const over = { "data-over": isOver };
  return (
    <DividerRow
      {...props}
      rowRef={setNodeRef}
      rowProps={{ ...attributes, ...listeners, ...over, style }}
    />
  );
}
