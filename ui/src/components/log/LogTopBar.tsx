import {
  ArrowDown,
  ArrowUp,
  Copy,
  Download,
  MoreHorizontal,
  Radio,
  RefreshCw,
  SquarePen,
  Upload,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { LogSearchField } from "@/components/log/LogSearchField";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Separator } from "@/components/ui/separator";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useEditorConfigured } from "@/hooks/useExternalEditor";
import type { LogOutput } from "@/hooks/useLogOutput";
import type { useLogView } from "@/hooks/useLogView";

type LogTopBarProps = {
  view: ReturnType<typeof useLogView>;
  onGoToLine: () => void;
  onStep: (step: 1 | -1) => void;
  live: boolean;
  onLive: () => void;
  onRefresh: () => void;
  refreshing: boolean;
  onUpload: () => void;
  uploading: boolean;
  /** Whether a log file is open, for the actions that need one. */
  hasFile: boolean;
  onOpenInEditor: () => void;
  output: LogOutput;
  onAllTraces: (expanded: boolean) => void;
};

/** What you do with the log: search it, jump between errors, follow it, and the rest in a menu. */
export function LogTopBar(props: LogTopBarProps) {
  const { t } = useTranslation();
  return (
    <div className="flex items-center gap-2 border-b px-3 py-2">
      <LogSearchField {...props.view} />
      <IconButton label={t("log.previousError")} onClick={() => props.onStep(-1)}>
        <ArrowUp />
      </IconButton>
      <IconButton label={t("log.nextError")} onClick={() => props.onStep(1)}>
        <ArrowDown />
      </IconButton>
      <Button
        variant={props.live ? "default" : "outline"}
        size="sm"
        aria-pressed={props.live}
        onClick={props.onLive}
      >
        <Radio /> {t("log.live")}
      </Button>
      <LogActionsMenu {...props} />
    </div>
  );
}

type IconButtonProps = { label: string; onClick: () => void; children: React.ReactNode };

function IconButton({ label, onClick, children }: IconButtonProps) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button variant="outline" size="icon" aria-label={label} onClick={onClick}>
          {children}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}

/** Refresh, upload, open in the editor, and saving or copying the lines the filters leave. */
function LogActionsMenu(props: LogTopBarProps) {
  const { t } = useTranslation();
  const editorConfigured = useEditorConfigured();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" aria-label={t("log.actions")}>
          <MoreHorizontal />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem disabled={props.refreshing} onSelect={props.onRefresh}>
          <RefreshCw /> {t("log.refresh")}
        </DropdownMenuItem>
        <DropdownMenuItem disabled={props.uploading || !props.hasFile} onSelect={props.onUpload}>
          <Upload /> {t("log.upload.button")}
        </DropdownMenuItem>
        {editorConfigured && (
          <DropdownMenuItem disabled={!props.hasFile} onSelect={props.onOpenInEditor}>
            <SquarePen /> {t("editor.openInEditor")}
          </DropdownMenuItem>
        )}
        <LogOutputActions output={props.output} onAllTraces={props.onAllTraces} />
        <LogNavigationActions view={props.view} onGoToLine={props.onGoToLine} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function LogNavigationActions({ view, onGoToLine }: Pick<LogTopBarProps, "view" | "onGoToLine">) {
  const { t } = useTranslation();
  return (
    <>
      <Separator className="my-1" />
      <DropdownMenuItem onSelect={onGoToLine}>
        {t("log.goToLine")} <span className="ml-auto text-xs text-muted-foreground">Ctrl+G</span>
      </DropdownMenuItem>
      <DropdownMenuItem onSelect={() => view.stepBookmark(-1)}>
        {t("log.previousBookmark")}{" "}
        <span className="ml-auto text-xs text-muted-foreground">Shift+F2</span>
      </DropdownMenuItem>
      <DropdownMenuItem onSelect={() => view.stepBookmark(1)}>
        {t("log.nextBookmark")} <span className="ml-auto text-xs text-muted-foreground">F2</span>
      </DropdownMenuItem>
    </>
  );
}

function LogOutputActions({ output, onAllTraces }: Pick<LogTopBarProps, "output" | "onAllTraces">) {
  const { t } = useTranslation();
  return (
    <>
      <Separator className="my-1" />
      <DropdownMenuItem onSelect={() => onAllTraces(true)}>{t("log.expandAll")}</DropdownMenuItem>
      <DropdownMenuItem onSelect={() => onAllTraces(false)}>
        {t("log.collapseAll")}
      </DropdownMenuItem>
      <Separator className="my-1" />
      <DropdownMenuItem disabled={output.empty} onSelect={() => void output.save()}>
        <Download /> {t("log.export.save")}
      </DropdownMenuItem>
      <DropdownMenuItem disabled={output.empty} onSelect={() => void output.copy()}>
        <Copy /> {t("log.export.copy")}
      </DropdownMenuItem>
    </>
  );
}
