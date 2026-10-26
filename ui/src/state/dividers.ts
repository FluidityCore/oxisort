import type { Divider } from "@/lib/types";

export type { Divider };

/** A row of the active list as shown: a mod, or a divider between mods. */
export type ActiveRow = { kind: "mod"; id: string } | { kind: "divider"; id: string };

/** Prefix of divider ids, so they never clash with a mod id in the sortable list. */
export const DIVIDER_PREFIX = "divider:";

export function newDividerId(): string {
  return `${DIVIDER_PREFIX}${crypto.randomUUID()}`;
}

/**
 * The active list as shown: the dividers anchored to the top, then each mod
 * followed by the dividers anchored to it. A divider whose mod isn't active
 * counts as anchored to the top.
 */
export function rowsOf(active: string[], dividers: Divider[]): ActiveRow[] {
  const known = new Set(active);
  const anchoredTo = (anchor: string | null) =>
    dividers
      .filter(
        (d) =>
          (d.after_mod_id !== null && known.has(d.after_mod_id) ? d.after_mod_id : null) === anchor,
      )
      .map((d): ActiveRow => ({ kind: "divider", id: d.id }));
  return [
    ...anchoredTo(null),
    ...active.flatMap((id): ActiveRow[] => [{ kind: "mod", id }, ...anchoredTo(id)]),
  ];
}

/** The mod ids and dividers (each anchored to the mod right before it) that `rows` describe. */
export function fromRows(
  rows: ActiveRow[],
  dividers: Divider[],
): { active: string[]; dividers: Divider[] } {
  const byId = new Map(dividers.map((d) => [d.id, d]));
  const active: string[] = [];
  const placed: Divider[] = [];
  for (const row of rows) {
    if (row.kind === "mod") {
      active.push(row.id);
      continue;
    }
    const divider = byId.get(row.id);
    if (divider) placed.push({ ...divider, after_mod_id: active.at(-1) ?? null });
  }
  return { active, dividers: placed };
}

/** The rows with `id` taken out and put back at `to` (an index of the rows without it). */
export function moveRow(rows: ActiveRow[], id: string, to: number): ActiveRow[] {
  const moved = rows.find((row) => row.id === id);
  if (!moved) return rows;
  const rest = rows.filter((row) => row.id !== id);
  const at = Math.min(Math.max(to, 0), rest.length);
  return [...rest.slice(0, at), moved, ...rest.slice(at)];
}

/**
 * Dividers after `active` changed to `next` by sorting or replacing it: each one
 * stays after its mod; if that mod is gone, it keeps its place by position.
 */
export function followAnchors(dividers: Divider[], previous: string[], next: string[]): Divider[] {
  const present = new Set(next);
  return dividers.map((divider) => {
    const { after_mod_id: anchor } = divider;
    if (anchor === null || present.has(anchor)) return divider;
    const count = previous.indexOf(anchor) + 1;
    return { ...divider, after_mod_id: next[Math.min(count, next.length) - 1] ?? null };
  });
}

/** Dividers after `removed` mods left the list: each stays where it was, after the last mod that stayed. */
export function stayAfterRemoval(
  dividers: Divider[],
  previous: string[],
  removed: ReadonlySet<string>,
): Divider[] {
  return dividers.map((divider) => {
    let at = divider.after_mod_id === null ? -1 : previous.indexOf(divider.after_mod_id);
    while (at >= 0 && removed.has(previous[at])) at -= 1;
    return { ...divider, after_mod_id: at < 0 ? null : previous[at] };
  });
}

/** Rows to show, hiding the mods under each collapsed divider up to the next one. */
export function visibleRows(rows: ActiveRow[], collapsed: ReadonlySet<string>): ActiveRow[] {
  let hiding = false;
  return rows.filter((row) => {
    if (row.kind === "divider") {
      hiding = collapsed.has(row.id);
      return true;
    }
    return !hiding;
  });
}

/** Two divider lists that put the same names in the same places. */
export function sameDividers(a: Divider[], b: Divider[]): boolean {
  return (
    a.length === b.length &&
    a.every(
      (d, i) => d.id === b[i].id && d.name === b[i].name && d.after_mod_id === b[i].after_mod_id,
    )
  );
}
