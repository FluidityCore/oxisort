import type { Seed } from "@/bindings";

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
