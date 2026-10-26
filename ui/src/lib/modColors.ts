/** The colors a mod can be marked with; the backend refuses any other. */
export const MOD_COLORS = [
  "red",
  "orange",
  "yellow",
  "green",
  "blue",
  "purple",
  "pink",
  "gray",
] as const;

export type ModColor = (typeof MOD_COLORS)[number];

const SWATCHES: Record<ModColor, string> = {
  red: "oklch(0.637 0.237 25.331)",
  orange: "oklch(0.705 0.213 47.604)",
  yellow: "oklch(0.795 0.184 86.047)",
  green: "oklch(0.723 0.219 149.579)",
  blue: "oklch(0.623 0.214 259.815)",
  purple: "oklch(0.627 0.265 303.9)",
  pink: "oklch(0.656 0.241 354.308)",
  gray: "oklch(0.551 0.027 264.364)",
};

/** The CSS color of a stored color id; `undefined` for none or an unknown one. */
export function swatch(color: string | null | undefined): string | undefined {
  return color && color in SWATCHES ? SWATCHES[color as ModColor] : undefined;
}
