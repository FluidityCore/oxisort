import { LoaderCircle } from "lucide-react";
import { forwardRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Virtuoso, type ListProps } from "react-virtuoso";

import type { LogContent } from "@/bindings";
import { LogEntryRow } from "@/components/log/LogEntryRow";
import { LogEntryMenu } from "@/components/log/LogEntryMenu";
import { LogGoToLine } from "@/components/log/LogGoToLine";
import { LogMinimap } from "@/components/log/LogMinimap";
import { LogSidebar } from "@/components/log/LogSidebar";
import { LogTopBar } from "@/components/log/LogTopBar";
import { LogUploadDialogs } from "@/components/log/LogUploadDialogs";
import { useOpenInEditor } from "@/hooks/useExternalEditor";
import { useLogOutput, type LogOutput } from "@/hooks/useLogOutput";
import { useLogUpload } from "@/hooks/useLogUpload";
import { useLogView } from "@/hooks/useLogView";
import { useLogModUpdates, type LogUpdateSources } from "@/hooks/useLogModUpdates";
import { useLogShortcuts } from "@/hooks/useLogShortcuts";
import type { ModsById } from "@/lib/types";
import { RECENT_DAYS } from "@/lib/recentUpdates";

const NO_MODS: ModsById = {};
const NO_UPDATES: LogUpdateSources = { stats: null, days: RECENT_DAYS, updates: [] };
type View = ReturnType<typeof useLogView>;
type LogViewProps = {
  gameId: string;
  /** The game's name, as the hint about the log's times says it. */
  gameName: string;
  mods?: ModsById;
  onGoToMod?: (id: string) => void;
  initialFile?: string;
  updateSources?: LogUpdateSources;
};

/** The virtualized log with its file, filters, diagnosis and actions. */
export function LogView({
  gameId,
  gameName,
  mods = NO_MODS,
  onGoToMod,
  initialFile,
  updateSources = NO_UPDATES,
}: LogViewProps) {
  const view = useLogView(gameId, mods, initialFile);
  const updates = useLogModUpdates(gameId, view.errors, updateSources);
  const [goOpen, setGoOpen] = useState(false);
  useLogShortcuts(view, () => setGoOpen(true));
  const upload = useLogUpload(gameId, view.name);
  const editor = useOpenInEditor(gameId);
  const output = useLogOutput(view.exported);
  const openInEditor = () => view.name && void editor.openLog(view.name);
  return (
    <main className="flex min-h-0 flex-1" data-testid="log-view">
      <Sidebar view={view} mods={mods} output={output} onGoToMod={onGoToMod} updates={updates} />
      <LogMain
        view={view}
        gameName={gameName}
        output={output}
        upload={upload}
        onOpenInEditor={openInEditor}
        onGoToLine={() => setGoOpen(true)}
      />
      <LogUploadDialogs upload={upload} />
      <LogGoToLine open={goOpen} onOpenChange={setGoOpen} onGo={view.goToLine} />
    </main>
  );
}

type SidebarProps = {
  view: View;
  mods: ModsById;
  output: LogOutput;
  onGoToMod?: (id: string) => void;
  updates: ReturnType<typeof useLogModUpdates>;
};

function Sidebar({ view, mods, output, onGoToMod, updates }: SidebarProps) {
  const { filter } = view;
  return (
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
      grouped={view.grouped}
      onGrouped={view.toggleGrouped}
      {...updates}
      comparison={view.comparison}
      onGoToMod={onGoToMod}
      comfort={view}
    />
  );
}

type LogMainProps = {
  view: View;
  gameName: string;
  output: LogOutput;
  upload: ReturnType<typeof useLogUpload>;
  onOpenInEditor: () => void;
  onGoToLine: () => void;
};

function LogMain({ view, gameName, output, upload, onOpenInEditor, onGoToLine }: LogMainProps) {
  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <LogTopBar
        view={view}
        onGoToLine={onGoToLine}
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
        onAllTraces={view.setAllTraces}
      />
      {view.content && <LogInfo content={view.content} />}
      <TimesHint
        game={gameName}
        times={output.times}
        empty={view.rows.length === 0}
        hasTimes={view.hasTimes}
      />
      <LogBody view={view} output={output} />
    </div>
  );
}

function TimesHint({
  game,
  times,
  empty,
  hasTimes,
}: {
  game: string;
  times: boolean;
  empty: boolean;
  hasTimes: boolean;
}) {
  const { t } = useTranslation();
  if (!times || empty || hasTimes) return null;
  return <p className="px-3 pt-1 text-xs text-muted-foreground">{t("log.timesHint", { game })}</p>;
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

function LogBody({ view, output }: { view: View; output: LogOutput }) {
  const { t } = useTranslation();
  if (view.state.status === "loading")
    return (
      <Notice>
        <LoaderCircle className="animate-spin" /> {t("log.loading")}
      </Notice>
    );
  if (view.state.status === "error") return <Notice>{view.state.message}</Notice>;
  if (!view.content) return <Notice>{t("log.noFiles")}</Notice>;
  if (view.rows.length === 0)
    return <Notice>{view.total === 0 ? t("log.empty") : t("log.noMatches")}</Notice>;
  return <VirtualLog view={view} times={output.times} />;
}

/** Virtuoso reads its components from this object, so wrapped lines pass an empty one, never undefined. */
const WRAPPED = {};

const UNWRAPPED = {
  List: forwardRef<HTMLDivElement, ListProps>(function WideLogList({ style, children }, ref) {
    return (
      <div ref={ref} style={{ ...style, width: "max-content", minWidth: "100%" }}>
        {children}
      </div>
    );
  }),
};

function VirtualLog({ view, times }: { view: View; times: boolean }) {
  const { list } = view;
  return (
    <div className="flex min-h-0 flex-1">
      <Virtuoso
        // Virtuoso can't swap its components while mounted, so each wrap mode gets its own list.
        key={view.preferences.wrap.value ? "wrapped" : "unwrapped"}
        ref={list}
        className="min-w-0 flex-1"
        data={view.rows}
        context={view.currentEntryId}
        components={view.preferences.wrap.value ? WRAPPED : UNWRAPPED}
        followOutput={view.live ? "auto" : false}
        computeItemKey={(_, row) => row.key}
        itemContent={(_, row, selected) => (
          <LogEntryMenu view={view} row={row}>
            <LogEntryRow
              row={row}
              current={
                row.entryId === selected &&
                (view.currentLine === null ? row.depth === 0 : row.number === view.currentLine)
              }
              times={times}
              numbers={view.preferences.numbers.value}
              wrap={view.preferences.wrap.value}
              ranges={view.search.ranges.get(row.number)}
              onTrace={view.toggleTrace}
              onGroup={view.toggleGroup}
            />
          </LogEntryMenu>
        )}
      />
      <LogMinimap marks={view.marks} current={view.currentEntryId} onJump={view.jump} />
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
