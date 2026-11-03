import { useState } from "react";
import type { InstanceSummary_Serialize } from "@/bindings";
import { instanceOrder, instanceView, type InstanceOrder } from "@/lib/instanceView";

function load(gameId: string): InstanceOrder {
  try {
    return instanceOrder(localStorage.getItem(`oxisort.instanceOrder.${gameId}`));
  } catch {
    return "manual";
  }
}

export function useInstanceView(gameId: string, instances: InstanceSummary_Serialize[]) {
  const [query, setQuery] = useState("");
  const [orders, setOrders] = useState<Record<string, InstanceOrder>>({});
  const order = orders[gameId] ?? load(gameId);
  const changeOrder = (value: string) => {
    const next = instanceOrder(value);
    setOrders((current) => ({ ...current, [gameId]: next }));
    try {
      localStorage.setItem(`oxisort.instanceOrder.${gameId}`, next);
    } catch {
      // The choice still works until the app closes when storage is unavailable.
    }
  };
  return {
    query,
    setQuery,
    order,
    changeOrder,
    visible: instanceView(instances, query, order),
    reorderable: order === "manual" && query.trim() === "",
  };
}
