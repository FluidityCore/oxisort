import { OctagonX, TriangleAlert } from "lucide-react";

import type { Issue } from "@/lib/types";

/** The worst severity among `issues`: red for errors, amber for warnings. */
export function IssueIcon({ issues }: { issues: Issue[] | undefined }) {
  if (!issues?.length) return null;
  if (issues.some((issue) => issue.severity === "Error")) {
    return <OctagonX className="size-4 shrink-0 text-destructive" aria-label="Has errors" />;
  }
  return <TriangleAlert className="size-4 shrink-0 text-warning" aria-label="Has warnings" />;
}
