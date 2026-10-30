import {
  ArrowDown,
  ArrowUp,
  Copy,
  Download,
  MoreHorizontal,
  Radio,
  RefreshCw,
  Search,
  SquarePen,
  Upload,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useEditorConfigured } from "@/hooks/useExternalEditor";
import type { LogOutput } from "@/hooks/useLogOutput";

type LogTopBarProps = {
  search: string;
  onSearch: (search: string) => void;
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
      <div className="relative min-w-0 flex-1">
        <Search className="pointer-events-none absolute top-2 left-2 size-4 text-muted-foreground" />
        <Input
          aria-label={t("log.search")}
          placeholder={t("log.search")}
          className="pl-8"
          value={props.search}
          onChange={(event) => props.onSearch(event.target.value)}
        />
      </div>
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
      </DropdownMenuContent>
    </DropdownMenu>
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
