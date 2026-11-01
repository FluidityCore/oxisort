import type { ListOrigin, Seed } from "@/bindings";

export type InstanceStart = Exclude<Seed["kind"], "Separate">;
type SeparateOptions = { enabled: boolean; gameDir: string; copyConfig: boolean };

/** Keep folder-only and clone starts intact unless separate data was explicitly chosen. */
export function instanceSeed(start: InstanceStart, from: string, separate: SeparateOptions): Seed {
  if (separate.enabled)
    return {
      kind: "Separate",
      from,
      game_dir: separate.gameDir.trim(),
      copy_config: separate.copyConfig,
    };
  return start === "Empty" ? { kind: "Empty" } : { kind: start, from };
}

export type ListKind = ListOrigin["kind"];
export const LIST_KINDS: ListKind[] = ["Link", "Collection", "File", "Save"];

/** Whether the origin is typed in the dialog, rather than picked from a file dialog. */
export function isTyped(kind: ListKind): kind is "Link" | "Collection" {
  return kind === "Link" || kind === "Collection";
}

/** The origin the dialog describes, or `null` while a typed one is still empty. */
export function listOrigin(kind: ListKind, text: string): ListOrigin | null {
  if (!isTyped(kind)) return { kind } as ListOrigin;
  const link = text.trim();
  return link === "" ? null : ({ kind, link } as ListOrigin);
}
