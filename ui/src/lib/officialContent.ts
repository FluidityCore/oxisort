import type { OfficialContent } from "@/bindings";

/**
 * Ids of the official content that `ids` can't rely on: what the game
 * requires, and what the list activates, but isn't installed.
 */
export function missingOfficial(official: OfficialContent[], ids: string[]): string[] {
  const active = new Set(ids);
  return official
    .filter((content) => !content.installed && (content.required || active.has(content.id)))
    .map((content) => content.id);
}
