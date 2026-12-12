import { t } from "i18next";

import type { GameTerms } from "@/bindings";
import { isDeletableSource } from "@/lib/modActions";
import type { GamePaths, Mod, ScanIssue } from "@/lib/types";

/** One mod id installed in several folders, the copy Oxisort uses first. */
export type DuplicateGroup = { id: string; name: string; copies: Mod[] };

/** The duplicated mods, by name. */
export function duplicateGroups(copies: Record<string, Mod[]>): DuplicateGroup[] {
  return Object.entries(copies)
    .map(([id, list]) => ({ id, name: list[0].name, copies: list }))
    .sort((a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
}

/** The unreadable folders the user hasn't chosen to ignore. */
export function visibleUnreadable(issues: ScanIssue[], ignored: string[]): ScanIssue[] {
  const hidden = new Set(ignored);
  return issues.filter((issue) => !hidden.has(issue.path));
}

/** Why a mod folder couldn't be read, in the interface's language and the game's terms. */
export function scanIssueText(issue: ScanIssue, terms: GameTerms): string {
  return issue.kind === "MissingManifest"
    ? t("integrity.unreadable.missingManifest", { manifest: terms.manifest })
    : issue.message;
}

/** The label of the mod root that holds `path`, if any. */
function sourceOf(path: string, roots: GamePaths["mod_roots"]): string | null {
  const root = roots.find(
    (found) => path.startsWith(found.path) && /[\\/]/.test(path.charAt(found.path.length)),
  );
  return root ? root.label : null;
}

/** Whether the folder an unreadable `path` is in can be deleted (it's in a root of local mods). */
export function isUnreadableDeletable(path: string, roots: GamePaths["mod_roots"]): boolean {
  const source = sourceOf(path, roots);
  return source !== null && isDeletableSource(source);
}
