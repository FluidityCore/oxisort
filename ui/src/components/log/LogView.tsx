import { LoaderCircle } from "lucide-react";
import type { RefObject } from "react";
import { useTranslation } from "react-i18next";
import { Virtuoso, type VirtuosoHandle } from "react-virtuoso";

import type { LogContent } from "@/bindings";
import { LogStatsBar } from "@/components/log/LogStats";
import { LogToolbar } from "@/components/log/LogToolbar";
import { LogUploadDialogs } from "@/components/log/LogUploadDialogs";
import { useOpenInEditor } from "@/hooks/useExternalEditor";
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
 * A game log file, virtualized, with live following, filters by kind, text and
 * mod, navigation between errors, statistics, and upload.
 */
export function LogView({ gameId, mods = NO_MODS }: { gameId: string; mods?: ModsById }) {
  const view = useLogView(gameId, mods);
  const upload = useLogUpload(gameId, view.name);
  const editor = useOpenInEditor(gameId);
  const files = view.state.status === "ready" ? view.state.files : [];
  const { filter } = view;
  return (
    <main className="flex min-h-0 flex-1 flex-col" data-testid="log-view">
      <LogToolbar
        files={files}
        selected={view.name}
        onSelect={view.select}
        kind={filter.kind}
        onKind={filter.setKind}
        search={filter.search}
        onSearch={filter.setSearch}
        mods={mods}
        modId={filter.modId}
        onMod={filter.setModId}
        live={view.live}
        onLive={view.toggleLive}
        onStep={view.step}
        onRefresh={view.refresh}
        refreshing={view.state.status === "loading"}
        onUpload={upload.ask}
        uploading={upload.uploading}
        onOpenInEditor={() => view.name && void editor.openLog(view.name)}
      />
      {view.content && <LogInfo content={view.content} />}
      {view.content && <LogStatsBar stats={view.stats} />}
      <LogBody view={view} />
      <LogUploadDialogs upload={upload} />
    </main>
  );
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

function LogBody({ view }: { view: View }) {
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
  return <LogLines lines={view.shown} current={view.current} live={view.live} list={view.list} />;
}

type LogLinesProps = {
  lines: Line[];
  current: Line | null;
  live: boolean;
  list: RefObject<VirtuosoHandle | null>;
};

function LogLines({ lines, current, live, list }: LogLinesProps) {
  return (
    <Virtuoso
      ref={list}
      className="flex-1"
      data={lines}
      context={current}
      followOutput={live ? "auto" : false}
      itemContent={(_, line, selected) => <LogLine line={line} current={line === selected} />}
    />
  );
}

function LogLine({ line, current }: { line: Line; current: boolean }) {
  return (
    <div
      data-testid="log-line"
      data-level={line.level === "info" ? undefined : line.level}
      data-current={current || undefined}
      className={`px-3 font-mono text-xs break-all whitespace-pre-wrap ${LINE_STYLES[line.level]} ${current ? "ring-1 ring-ring ring-inset" : ""}`}
    >
      {line.text || " "}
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
