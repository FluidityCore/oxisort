import { ArrowDown, ArrowUp, Radio, RefreshCw, Search, SquarePen, Upload } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";

import type { LogFile } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useEditorConfigured } from "@/hooks/useExternalEditor";
import { LOG_KINDS, type LogKind } from "@/lib/logLines";
import type { ModsById } from "@/lib/types";

const SELECT = "h-8 rounded-md border bg-background px-2 text-sm";

type LogToolbarProps = {
  files: LogFile[];
  selected: string | null;
  onSelect: (name: string) => void;
  kind: LogKind;
  onKind: (kind: LogKind) => void;
  search: string;
  onSearch: (search: string) => void;
  mods: ModsById;
  modId: string;
  onMod: (id: string) => void;
  live: boolean;
  onLive: () => void;
  onStep: (step: 1 | -1) => void;
  onRefresh: () => void;
  refreshing: boolean;
  onUpload: () => void;
  uploading: boolean;
  /** Opens the selected log in the text editor. */
  onOpenInEditor: () => void;
};

/** The log's controls: file, filters, search, live mode, error navigation and upload. */
export function LogToolbar(props: LogToolbarProps) {
  const { t } = useTranslation();
  const editorConfigured = useEditorConfigured();
  return (
    <div className="flex flex-wrap items-center gap-2 border-b px-3 py-2">
      {props.files.length > 0 && (
        <LogPicker files={props.files} selected={props.selected} onSelect={props.onSelect} />
      )}
      <select
        aria-label={t("log.filter")}
        className={SELECT}
        value={props.kind}
        onChange={(event) => props.onKind(event.target.value as LogKind)}
      >
        {LOG_KINDS.map((kind) => (
          <option key={kind} value={kind}>
            {t(`log.kind.${kind}`)}
          </option>
        ))}
      </select>
      <ModPicker mods={props.mods} value={props.modId} onChange={props.onMod} />
      <div className="relative">
        <Search className="pointer-events-none absolute top-2 left-2 size-4 text-muted-foreground" />
        <Input
          aria-label={t("log.search")}
          placeholder={t("log.search")}
          className="w-52 pl-8"
          value={props.search}
          onChange={(event) => props.onSearch(event.target.value)}
        />
      </div>
      <ErrorSteps onStep={props.onStep} />
      <Button
        variant={props.live ? "default" : "outline"}
        size="sm"
        aria-pressed={props.live}
        onClick={props.onLive}
      >
        <Radio /> {t("log.live")}
      </Button>
      <Button variant="outline" size="sm" onClick={props.onRefresh} disabled={props.refreshing}>
        <RefreshCw /> {t("log.refresh")}
      </Button>
      <Button
        variant="outline"
        size="sm"
        onClick={props.onUpload}
        disabled={props.uploading || !props.selected}
      >
        <Upload /> {t("log.upload.button")}
      </Button>
      {editorConfigured && (
        <Button
          variant="outline"
          size="sm"
          onClick={props.onOpenInEditor}
          disabled={!props.selected}
        >
          <SquarePen /> {t("editor.openInEditor")}
        </Button>
      )}
    </div>
  );
}

function ErrorSteps({ onStep }: { onStep: (step: 1 | -1) => void }) {
  const { t } = useTranslation();
  return (
    <div className="flex gap-1">
      <Button variant="outline" size="sm" onClick={() => onStep(-1)}>
        <ArrowUp /> {t("log.previousError")}
      </Button>
      <Button variant="outline" size="sm" onClick={() => onStep(1)}>
        <ArrowDown /> {t("log.nextError")}
      </Button>
    </div>
  );
}

type LogPickerProps = Pick<LogToolbarProps, "files" | "selected" | "onSelect">;

function LogPicker({ files, selected, onSelect }: LogPickerProps) {
  const { t, i18n } = useTranslation();
  return (
    <select
      aria-label={t("log.file")}
      className={SELECT}
      value={selected ?? ""}
      onChange={(event) => onSelect(event.target.value)}
    >
      {files.map((file) => (
        <option key={file.name} value={file.name}>
          {file.name} · {new Date(file.modified * 1000).toLocaleString(i18n.language)}
        </option>
      ))}
    </select>
  );
}

type ModPickerProps = { mods: ModsById; value: string; onChange: (id: string) => void };

/** Narrows the log to the lines that mention one mod. */
function ModPicker({ mods, value, onChange }: ModPickerProps) {
  const { t } = useTranslation();
  const sorted = useMemo(
    () => Object.values(mods).sort((a, b) => a.name.localeCompare(b.name)),
    [mods],
  );
  return (
    <select
      aria-label={t("log.mod")}
      className={`${SELECT} max-w-48`}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    >
      <option value="">{t("log.allMods")}</option>
      {sorted.map((mod) => (
        <option key={mod.id.id} value={mod.id.id}>
          {mod.name}
        </option>
      ))}
    </select>
  );
}
