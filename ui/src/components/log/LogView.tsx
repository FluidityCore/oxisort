import { LoaderCircle } from "lucide-react";
import type { RefObject } from "react";
import { useTranslation } from "react-i18next";
import { Virtuoso, type VirtuosoHandle } from "react-virtuoso";

import type { LogContent } from "@/bindings";
import { LogSidebar } from "@/components/log/LogSidebar";
import { LogTopBar } from "@/components/log/LogTopBar";
import { LogUploadDialogs } from "@/components/log/LogUploadDialogs";
import { useOpenInEditor } from "@/hooks/useExternalEditor";
import { useLogOutput, type LogOutput } from "@/hooks/useLogOutput";
import { useLogUpload } from "@/hooks/useLogUpload";
import { useLogView } from "@/hooks/useLogView";
import type { LogLine as Line } from "@/lib/logLines";
import type { ModsById } from "@/lib/types";

const NO_MODS: ModsById = {};

const LINE_STYLES = {
  error: "bg-destructive/15 text-destructive",
  warning: "bg-warning/15 text-warning",
  info: "",
};

/**
 * A game log file, virtualized: a sidebar picks what it shows (file, kind of
 * line with its count, mod, times) and a bar above does things with it (search,
 * error navigation, live following, refresh, upload, editor, export).
 */
export function LogView({ gameId, mods = NO_MODS }: { gameId: string; mods?: ModsById }) {
  const view = useLogView(gameId, mods);
  const upload = useLogUpload(gameId, view.name);
  const editor = useOpenInEditor(gameId);
  const output = useLogOutput(view.shown);
  const openInEditor = () => view.name && void editor.openLog(view.name);
  const { filter } = view;
  return (
    <main className="flex min-h-0 flex-1" data-testid="log-view">
      <LogSidebar
        files={view.state.status === "ready" ? view.state.files : []}
        selected={view.name}
        onSelect={view.select}
        kind={filter.kind}
        onKind={filter.setKind}
        stats={view.stats}
        total={view.total}
        mods={mods}
        modId={filter.modId}
        onMod={filter.setModId}
        times={output.times}
        onTimes={output.toggleTimes}
      />
      <LogMain view={view} output={output} upload={upload} onOpenInEditor={openInEditor} />
      <LogUploadDialogs upload={upload} />
    </main>
  );
}

type LogMainProps = {
  view: View;
  output: LogOutput;
  upload: ReturnType<typeof useLogUpload>;
  onOpenInEditor: () => void;
};

/** The bar of actions above the log's lines, and the lines. */
function LogMain({ view, output, upload, onOpenInEditor }: LogMainProps) {
  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <LogTopBar
        search={view.filter.search}
        onSearch={view.filter.setSearch}
        onStep={view.step}
        live={view.live}
        onLive={view.toggleLive}
        onRefresh={view.refresh}
        refreshing={view.state.status === "loading"}
        onUpload={upload.ask}
        uploading={upload.uploading}
        hasFile={!!view.name}
        onOpenInEditor={onOpenInEditor}
        output={output}
      />
      {view.content && <LogInfo content={view.content} />}
      <TimesHint times={output.times} lines={view.shown} />
      <LogBody view={view} output={output} />
    </div>
  );
}

/** Why the time column is empty: the game doesn't write times, only following the log gives them. */
function TimesHint({ times, lines }: { times: boolean; lines: Line[] }) {
  const { t } = useTranslation();
  if (!times || lines.length === 0 || lines.some((line) => line.time)) return null;
  return <p className="px-3 pt-1 text-xs text-muted-foreground">{t("log.timesHint")}</p>;
}

function LogInfo({ content }: { content: LogContent }) {
  const { t } = useTranslation();
  const megabytes = (content.size / (1024 * 1024)).toFixed(1);
  return (
    <p className="truncate px-3 pt-1 text-xs text-muted-foreground">
      {content.truncated ? t("log.truncated", { megabytes }) : t("log.size", { megabytes })}
    </p>
  );
}

type View = ReturnType<typeof useLogView>;

function LogBody({ view, output }: { view: View; output: LogOutput }) {
  const { t } = useTranslation();
  if (view.state.status === "loading") {
    return (
      <Notice>
        <LoaderCircle className="animate-spin" /> {t("log.loading")}
      </Notice>
    );
  }
  if (view.state.status === "error") return <Notice>{view.state.message}</Notice>;
  if (!view.content) return <Notice>{t("log.noFiles")}</Notice>;
  if (view.shown.length === 0) {
    return <Notice>{view.total === 0 ? t("log.empty") : t("log.noMatches")}</Notice>;
  }
  return (
    <LogLines
      lines={view.shown}
      current={view.current}
      live={view.live}
      list={view.list}
      times={output.times}
    />
  );
}

type LogLinesProps = {
  lines: Line[];
  current: Line | null;
  live: boolean;
  list: RefObject<VirtuosoHandle | null>;
  /** Show each line's time in a column before it. */
  times: boolean;
};

function LogLines({ lines, current, live, list, times }: LogLinesProps) {
  return (
    <Virtuoso
      ref={list}
      className="flex-1"
      data={lines}
      context={current}
      followOutput={live ? "auto" : false}
      itemContent={(_, line, selected) => (
        <LogLine line={line} current={line === selected} times={times} />
      )}
    />
  );
}

type LogLineProps = { line: Line; current: boolean; times: boolean };

function LogLine({ line, current, times }: LogLineProps) {
  return (
    <div
      data-testid="log-line"
      data-level={line.level === "info" ? undefined : line.level}
      data-current={current || undefined}
      className={`flex gap-3 px-3 font-mono text-xs ${LINE_STYLES[line.level]} ${current ? "ring-1 ring-ring ring-inset" : ""}`}
    >
      {times && (
        <span
          data-testid="log-line-time"
          className="w-[8ch] shrink-0 text-muted-foreground tabular-nums"
        >
          {line.time ?? ""}
        </span>
      )}
      <span className="min-w-0 flex-1 break-all whitespace-pre-wrap">{line.text || " "}</span>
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
