import { t } from "i18next";
import { toast } from "sonner";

import type { ImportedPatch, PatchImport } from "@/bindings";

function titles(patches: ImportedPatch[]): string {
  return patches.map((patch) => patch.title).join(", ");
}

/**
 * Says what installing a shared list's mod patches did: which went in, which target mods the
 * instance lacks, and which couldn't be installed.
 */
export function reportPatchImport(report: PatchImport | null | undefined) {
  if (!report) return;
  const { installed, skipped } = report;
  if (installed.length > 0)
    toast.success(t("patches.import.installed", { titles: titles(installed) }));
  const absent = [...installed, ...skipped].filter((patch) => patch.missing.length > 0);
  if (absent.length > 0) {
    const details = absent
      .map((patch) => `${patch.title} (${patch.missing.join(", ")})`)
      .join("; ");
    toast.warning(t("patches.import.missingTargets", { details }), { duration: 15000 });
  }
  const invalid = skipped.filter((patch) => patch.missing.length === 0);
  if (invalid.length > 0) toast.warning(t("patches.import.invalid", { titles: titles(invalid) }));
}
