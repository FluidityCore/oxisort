import { ChevronUp } from "lucide-react";

import { IssueIcon } from "@/components/mods/IssueIcon";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { describeIssue } from "@/lib/messages";
import type { Issue, ModsById } from "@/lib/types";

type IssuesPanelProps = { issues: Issue[]; mods: ModsById; onSelect: (id: string) => void };

export function IssuesPanel({ issues, mods, onSelect }: IssuesPanelProps) {
  const errors = issues.filter((issue) => issue.severity === "Error").length;
  const warnings = issues.length - errors;
  return (
    <Collapsible className="border-t">
      <CollapsibleTrigger className="group flex w-full items-center gap-2 px-3 py-2 text-sm hover:bg-muted">
        <IssueIcon issues={issues} />
        <span>
          {errors} errors · {warnings} warnings
        </span>
        <ChevronUp className="ml-auto size-4 transition-transform group-data-[state=open]:rotate-180" />
      </CollapsibleTrigger>
      <CollapsibleContent className="max-h-48 overflow-y-auto border-t">
        {issues.map((issue, i) => (
          <button
            key={i}
            type="button"
            onClick={() => onSelect(issue.mod_id.id)}
            className="flex w-full items-center gap-2 px-3 py-1 text-left text-sm hover:bg-muted"
          >
            <IssueIcon issues={[issue]} />
            <span className="font-medium">{mods[issue.mod_id.id]?.name ?? issue.mod_id.id}</span>
            <span className="text-muted-foreground">{describeIssue(issue, mods)}</span>
          </button>
        ))}
      </CollapsibleContent>
    </Collapsible>
  );
}
