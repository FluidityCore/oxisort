const GIB = 1024 ** 3;
const MIB = 1024 ** 2;

/** Memory the running game uses, as the backend reports it. */
export type GameMemoryUse = { bytes: number; peakBytes: number };

/** The payload of the `game-memory` event. */
export type GameMemoryEvent = { game_id: string; bytes: number; peak_bytes: number };

/** "6.2 GB" or "850 MB", with the digits and separators of `language`. */
export function formatBytes(bytes: number, language: string): string {
  const gigabytes = bytes >= GIB;
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit: gigabytes ? "gigabyte" : "megabyte",
    unitDisplay: "short",
    maximumFractionDigits: gigabytes ? 1 : 0,
  }).format(bytes / (gigabytes ? GIB : MIB));
}
