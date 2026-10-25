import { useMemo, useState } from "react";
import { LoaderCircle, RefreshCw, TriangleAlert } from "lucide-react";
import { Virtuoso } from "react-virtuoso";

import type { LogContent, LogFile } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useLogs, type LogsState } from "@/hooks/useLogs";
import { logLevel, splitLog, visibleLines } from "@/lib/logLines";

const LINE_STYLES = {
  error: "bg-destructive/15 text-destructive",
  warning: "bg-warning/15 text-warning",
};

/** A game log file, virtualized, with errors and warnings highlighted. */
export function LogView({ gameId }: { gameId: string }) {
  const { state, select, refresh } = useLogs(gameId);
  const [errorsOnly, setErrorsOnly] = useState(false);
  return (
    <main className="flex min-h-0 flex-1 flex-col" data-testid="log-view">
      <div className="flex items-center gap-2 border-b px-3 py-2">
        {state.status === "ready" && state.files.length > 0 && (
          <LogPicker files={state.files} selected={state.selected} onSelect={select} />
        )}
        <Button
          variant={errorsOnly ? "default" : "outline"}
          size="sm"
          aria-pressed={errorsOnly}
          onClick={() => setErrorsOnly((on) => !on)}
        >
          <TriangleAlert /> Errors only
        </Button>
        <Button variant="outline" size="sm" onClick={refresh} disabled={state.status === "loading"}>
          <RefreshCw /> Refresh
        </Button>
        {state.status === "ready" && state.content && <LogInfo content={state.content} />}
      </div>
      <LogBody state={state} errorsOnly={errorsOnly} />
    </main>
  );
}

type LogPickerProps = {
  files: LogFile[];
  selected: string | null;
  onSelect: (name: string) => void;
};

function LogPicker({ files, selected, onSelect }: LogPickerProps) {
  return (
    <select
      aria-label="Log file"
      className="h-8 rounded-md border bg-background px-2 text-sm"
      value={selected ?? ""}
      onChange={(event) => onSelect(event.target.value)}
    >
      {files.map((file) => (
        <option key={file.name} value={file.name}>
          {file.name} · {new Date(file.modified * 1000).toLocaleString()}
        </option>
      ))}
    </select>
  );
}

function LogInfo({ content }: { content: LogContent }) {
  const megabytes = (content.size / (1024 * 1024)).toFixed(1);
  return (
    <p className="min-w-0 truncate text-xs text-muted-foreground">
      {content.truncated
        ? `Showing the end of a ${megabytes} MB log (the start is cut to keep this fast)`
        : `${megabytes} MB`}
    </p>
  );
}

function LogBody({ state, errorsOnly }: { state: LogsState; errorsOnly: boolean }) {
  if (state.status === "loading") {
    return (
      <Notice>
        <LoaderCircle className="animate-spin" /> Loading log…
      </Notice>
    );
  }
  if (state.status === "error") return <Notice>{state.message}</Notice>;
  if (!state.content) {
    return <Notice>No log files found. Launch the game once to create them.</Notice>;
  }
  return <LogLines text={state.content.text} errorsOnly={errorsOnly} />;
}

function LogLines({ text, errorsOnly }: { text: string; errorsOnly: boolean }) {
  const lines = useMemo(() => splitLog(text), [text]);
  const shown = useMemo(() => visibleLines(lines, errorsOnly), [lines, errorsOnly]);
  if (shown.length === 0) {
    return <Notice>{errorsOnly ? "No errors in this log" : "This log is empty"}</Notice>;
  }
  return (
    <Virtuoso className="flex-1" data={shown} itemContent={(_, line) => <LogLine line={line} />} />
  );
}

function LogLine({ line }: { line: string }) {
  const level = logLevel(line);
  return (
    <div
      data-testid="log-line"
      data-level={level ?? undefined}
      className={`px-3 font-mono text-xs break-all whitespace-pre-wrap ${level ? LINE_STYLES[level] : ""}`}
    >
      {line || " "}
    </div>
  );
}

function Notice({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex flex-1 items-center justify-center gap-2 text-sm text-muted-foreground">
      {children}
    </div>
  );
}
