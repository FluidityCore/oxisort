/** Load time from which a mod is slow (orange) and very slow (red), like RimSort's. */
const SLOW_MS = 1000;
const VERY_SLOW_MS = 5000;

export type LoadTimeLevel = "fast" | "slow" | "verySlow";

export function loadTimeLevel(ms: number): LoadTimeLevel {
  if (ms >= VERY_SLOW_MS) return "verySlow";
  return ms >= SLOW_MS ? "slow" : "fast";
}
