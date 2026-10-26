import { OctagonX, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { Issue } from "@/lib/types";

/** The worst severity among `issues`: red for errors, amber for warnings. */
export function IssueIcon({ issues }: { issues: Issue[] | undefined }) {
  const { t } = useTranslation();
  if (!issues?.length) return null;
  if (issues.some((issue) => issue.severity === "Error")) {
    return (
      <OctagonX
        className="size-4 shrink-0 text-destructive"
        aria-label={t("mods.issueIcon.hasErrors")}
      />
    );
  }
  return (
    <TriangleAlert
      className="size-4 shrink-0 text-warning"
      aria-label={t("mods.issueIcon.hasWarnings")}
    />
  );
}
