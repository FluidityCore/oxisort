import type { InstanceSummary_Serialize } from "../bindings";

export const INSTANCE_ORDERS = ["manual", "name", "lastPlayed", "mods", "version"] as const;
export type InstanceOrder = (typeof INSTANCE_ORDERS)[number];

export function instanceOrder(value: string | null): InstanceOrder {
  return INSTANCE_ORDERS.find((order) => order === value) ?? "manual";
}

/** Filtering and sorting never alter the saved manual order or the source array. */
export function instanceView(
  instances: readonly InstanceSummary_Serialize[],
  query: string,
  order: InstanceOrder,
): InstanceSummary_Serialize[] {
  const search = query.trim().toLocaleLowerCase();
  const visible = instances.filter((instance) =>
    instance.name.toLocaleLowerCase().includes(search),
  );
  if (order === "manual") return visible;
  return visible.sort((a, b) => compareInstances(a, b, order));
}

function compareInstances(
  a: InstanceSummary_Serialize,
  b: InstanceSummary_Serialize,
  order: Exclude<InstanceOrder, "manual">,
): number {
  const name = a.name.localeCompare(b.name, undefined, { sensitivity: "base", numeric: true });
  if (order === "name") return name;
  const left = field(a, order);
  const right = field(b, order);
  if (left === null) return right === null ? name : 1;
  if (right === null) return -1;
  const compared =
    typeof left === "number" && typeof right === "number"
      ? right - left
      : String(right).localeCompare(String(left), undefined, { numeric: true });
  return compared || name;
}

function field(
  instance: InstanceSummary_Serialize,
  order: Exclude<InstanceOrder, "manual" | "name">,
) {
  if (order === "mods") return instance.active_mod_count;
  return order === "version" ? instance.game_version : instance.last_played;
}
