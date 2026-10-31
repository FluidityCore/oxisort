import type { IssuesById } from "@/lib/types";

/** Counts validator issues for the list-level error and warning toggles. */
export function countFilterIssues(issues: IssuesById): { errors: number; warnings: number } {
  return Object.values(issues)
    .flat()
    .reduce(
      (counts, issue) => {
        if (issue.severity === "Error") counts.errors += 1;
        if (issue.severity === "Warning") counts.warnings += 1;
        return counts;
      },
      { errors: 0, warnings: 0 },
    );
}
