import { ChevronUp, FolderX } from "lucide-react";

import { IssueIcon } from "@/components/mods/IssueIcon";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { describeIssue } from "@/lib/messages";
import type { Issue, ModsById, ScanIssue } from "@/lib/types";

type IssuesPanelProps = {
  issues: Issue[];
  /** Folders the scan couldn't read (no About.xml, broken XML…). */
  scanIssues: ScanIssue[];
  mods: ModsById;
  onSelect: (id: string) => void;
};

export function IssuesPanel({ issues, scanIssues, mods, onSelect }: IssuesPanelProps) {
  const errors = issues.filter((issue) => issue.severity === "Error").length;
  const warnings = issues.length - errors;
  return (
    <Collapsible className="border-t">
      <CollapsibleTrigger className="group flex w-full items-center gap-2 px-3 py-2 text-sm hover:bg-muted">
        <IssueIcon issues={issues} />
        <span>
          {errors} errors · {warnings} warnings
          {scanIssues.length > 0 && ` · ${scanIssues.length} unreadable`}
        </span>
        <ChevronUp className="ml-auto size-4 transition-transform group-data-[state=open]:rotate-180" />
      </CollapsibleTrigger>
      <CollapsibleContent className="max-h-56 overflow-y-auto border-t">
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
        {scanIssues.length > 0 && <UnreadableMods scanIssues={scanIssues} />}
      </CollapsibleContent>
    </Collapsible>
  );
}

function UnreadableMods({ scanIssues }: { scanIssues: ScanIssue[] }) {
  return (
    <div className="border-t">
      <h3 className="px-3 pt-2 text-xs font-medium text-muted-foreground">
        Unreadable mods ({scanIssues.length})
      </h3>
      {scanIssues.map((issue) => (
        <div key={issue.path} className="flex items-start gap-2 px-3 py-1 text-sm">
          <FolderX className="mt-0.5 size-4 shrink-0 text-destructive" />
          <span className="break-all">{issue.path}</span>
          <span className="text-muted-foreground">{issue.message}</span>
        </div>
      ))}
    </div>
  );
}
