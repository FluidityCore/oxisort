import { ChevronUp, EyeOff, FolderX, Wrench } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { IssueIcon } from "@/components/mods/IssueIcon";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { CatalogEntries } from "@/lib/catalog";
import { scanIssueText } from "@/lib/integrity";
import { describeIssue } from "@/lib/messages";
import type { Issue, ModsById, ScanIssue } from "@/lib/types";
import type { IssueFixes } from "@/hooks/useIssueFixes";

/** How many mods a counter stands for, and whether the lists show only those. */
export type ListCounter = { count: number; on: boolean; onToggle: () => void };

type IssuesPanelProps = {
  issues: Issue[];
  /** Folders the scan couldn't read (missing or broken mod metadata…). */
  scanIssues: ScanIssue[];
  mods: ModsById;
  /** Names of the missing mods the catalog knows. */
  catalog: CatalogEntries;
  /** Missing mods plus missing dependencies. */
  missingCount: number;
  /** Some required mod is installed but inactive. */
  canActivateDependencies: boolean;
  /** How many issues the user chose to hide. */
  ignoredCount: number;
  /** Set while the list is compared with the latest save and some mods differ. */
  lastSave?: ListCounter;
  /** Set while some mods were updated recently. */
  recent?: ListCounter;
  onSelect: (id: string) => void;
  /** Hides this kind of issue of its mod, or every issue of the mod. */
  onIgnore: (issue: Issue, scope: "issue" | "mod") => void;
  /** The issues the game can fix itself, each with a button. */
  fixes: IssueFixes;
  /** Opens the list of ignored issues. */
  onShowIgnored: () => void;
  onShowMissing: () => void;
  onActivateDependencies: () => void;
};

export function IssuesPanel(props: IssuesPanelProps) {
  const { t } = useTranslation();
  const { issues, scanIssues, mods, catalog, missingCount, onSelect, onShowMissing } = props;
  const { canActivateDependencies, onActivateDependencies } = props;
  const { ignoredCount, onIgnore, onShowIgnored } = props;
  const errors = issues.filter((issue) => issue.severity === "Error").length;
  const warnings = issues.length - errors;
  return (
    <Collapsible className="border-t">
      <div className="flex items-center">
        <CollapsibleTrigger className="group flex flex-1 items-center gap-2 px-3 py-2 text-sm hover:bg-muted">
          <IssueIcon issues={issues} />
          <span>
            {t(scanIssues.length > 0 ? "issues.panel.summaryUnreadable" : "issues.panel.summary", {
              errors,
              warnings,
              unreadable: scanIssues.length,
            })}
          </span>
          <ChevronUp className="ml-auto size-4 transition-transform group-data-[state=open]:rotate-180" />
        </CollapsibleTrigger>
        {props.lastSave && (
          <CounterButton
            counter={props.lastSave}
            label={t("lastSave.counter", { count: props.lastSave.count })}
            title={t("lastSave.counterTitle")}
            testId="save-counter"
          />
        )}
        {props.recent && (
          <CounterButton
            counter={props.recent}
            label={t("recent.counter", { count: props.recent.count })}
            title={t("recent.counterTitle")}
            testId="recent-counter"
          />
        )}
        {ignoredCount > 0 && (
          <Button variant="ghost" size="sm" onClick={onShowIgnored}>
            <EyeOff /> {t("issues.panel.ignored", { count: ignoredCount })}
          </Button>
        )}
        {canActivateDependencies && (
          <Button variant="ghost" size="sm" onClick={onActivateDependencies}>
            {t("issues.panel.activateDependencies")}
          </Button>
        )}
        {missingCount > 0 && (
          <Button variant="ghost" size="sm" className="mx-2" onClick={onShowMissing}>
            {t("issues.panel.missing", { count: missingCount })}
          </Button>
        )}
      </div>
      <CollapsibleContent className="max-h-56 overflow-y-auto border-t">
        {issues.map((issue, i) => (
          <IssueRow
            key={i}
            issue={issue}
            fixes={props.fixes}
            mods={mods}
            catalog={catalog}
            onSelect={onSelect}
            onIgnore={onIgnore}
          />
        ))}
        {scanIssues.length > 0 && <UnreadableMods scanIssues={scanIssues} />}
      </CollapsibleContent>
    </Collapsible>
  );
}

type IssueRowProps = Pick<
  IssuesPanelProps,
  "mods" | "catalog" | "onSelect" | "onIgnore" | "fixes"
> & {
  issue: Issue;
};

function IssueRow({ issue, mods, catalog, onSelect, onIgnore, fixes }: IssueRowProps) {
  const { t } = useTranslation();
  const fixCode = fixes.fixable(issue);
  return (
    <div className="flex items-center hover:bg-muted" data-testid="issue-row">
      <button
        type="button"
        onClick={() => onSelect(issue.mod_id.id)}
        className="flex min-w-0 flex-1 items-center gap-2 px-3 py-1 text-left text-sm"
      >
        <IssueIcon issues={[issue]} />
        <span className="font-medium">{mods[issue.mod_id.id]?.name ?? issue.mod_id.id}</span>
        <span className="text-muted-foreground">{describeIssue(issue, mods, catalog)}</span>
      </button>
      {fixCode && (
        <Button variant="ghost" size="xs" onClick={() => fixes.fix(issue, fixCode)}>
          <Wrench /> {t(`issues.panel.fix.${fixCode}`, { defaultValue: fixCode })}
        </Button>
      )}
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="xs" className="mr-2">
            <EyeOff /> {t("issues.panel.ignore")}
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onSelect={() => onIgnore(issue, "issue")}>
            {t("issues.panel.ignoreIssue")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => onIgnore(issue, "mod")}>
            {t("issues.panel.ignoreMod")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}

function UnreadableMods({ scanIssues }: { scanIssues: ScanIssue[] }) {
  const { t } = useTranslation();
  return (
    <div className="border-t">
      <h3 className="px-3 pt-2 text-xs font-medium text-muted-foreground">
        {t("issues.panel.unreadableMods", { count: scanIssues.length })}
      </h3>
      {scanIssues.map((issue) => (
        <div key={issue.path} className="flex items-start gap-2 px-3 py-1 text-sm">
          <FolderX className="mt-0.5 size-4 shrink-0 text-destructive" />
          <span className="break-all">{issue.path}</span>
          <span className="text-muted-foreground">{scanIssueText(issue)}</span>
        </div>
      ))}
    </div>
  );
}

type CounterButtonProps = { counter: ListCounter; label: string; title: string; testId: string };

/** A count in the summary that narrows the lists to the mods it counts. */
function CounterButton({ counter, label, title, testId }: CounterButtonProps) {
  return (
    <Button
      variant={counter.on ? "secondary" : "ghost"}
      size="sm"
      aria-pressed={counter.on}
      title={title}
      data-testid={testId}
      onClick={counter.onToggle}
    >
      {label}
    </Button>
  );
}
