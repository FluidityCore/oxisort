import { t } from "i18next";

const SOURCES = ["official", "local", "workshop"] as const;
type Source = (typeof SOURCES)[number];

function isSource(source: string): source is Source {
  return SOURCES.some((known) => known === source);
}

/** A mod source (the label the backend gives its mod root) in the interface's language. */
export function sourceLabel(source: string): string {
  return isSource(source) ? t(`mods.source.${source}`) : source;
}
