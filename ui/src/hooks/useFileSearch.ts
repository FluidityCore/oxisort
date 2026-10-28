import { Channel } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import {
  commands,
  type FileSearchInfo,
  type SearchEvent_Deserialize,
  type SearchHit_Deserialize,
  type SearchHit_Serialize,
  type SearchOptions,
  type SearchScope,
  type SearchSummary,
} from "@/bindings";
import { copyText } from "@/lib/clipboard";
import { describeError } from "@/lib/messages";
import type { ReadyState } from "@/state/modListReducer";

/** A line that matches, as the backend sends it. */
export type SearchHit = SearchHit_Serialize;

export type ScopeChoice = "active" | "inactive" | "all" | "config";

export type SearchForm = Omit<SearchOptions, "query"> & { query: string; scope: ScopeChoice };

export type FileSearch = ReturnType<typeof useFileSearch>;

const INITIAL_FORM: SearchForm = {
  query: "",
  scope: "all",
  case_sensitive: false,
  regex: false,
  data_files_only: true,
  skip_translations: true,
  skip_git: true,
  skip_source: true,
  skip_textures: true,
};

/** The scope to send: the installed mods of the chosen list, or the config folder. */
function scopeOf(choice: ScopeChoice, ready: ReadyState | null): SearchScope {
  if (choice === "config" || !ready) return { kind: "Config" };
  const active = ready.active.filter((id) => id in ready.mods);
  const ids = {
    active,
    inactive: ready.inactive,
    all: [...active, ...ready.inactive],
  }[choice];
  return { kind: "Mods", mod_ids: ids };
}

const withModId = (hit: SearchHit_Deserialize): SearchHit => ({
  ...hit,
  mod_id: hit.mod_id ?? null,
});

/**
 * The file search dialog: its options, the search running in the backend and
 * the hits it streams back. Closing the dialog, or starting another search,
 * cancels the one that is running.
 */
export function useFileSearch(gameId: string, ready: ReadyState | null) {
  const [open, setOpenState] = useState(false);
  const [info, setInfo] = useState<FileSearchInfo | null>(null);
  const [form, setForm] = useState<SearchForm>(INITIAL_FORM);
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [summary, setSummary] = useState<SearchSummary | null>(null);
  const [searching, setSearching] = useState(false);
  /** Id of the search whose results are shown; events of any other are stale. */
  const current = useRef<string | null>(null);

  const cancel = useCallback(() => {
    if (current.current) void commands.cancelFileSearch(current.current);
  }, []);

  const clear = useCallback(() => {
    cancel();
    current.current = null;
    setHits([]);
    setSummary(null);
    setSearching(false);
  }, [cancel]);

  useEffect(() => {
    if (!open) return;
    let live = true;
    void commands.fileSearchInfo(gameId).then((result) => {
      if (live && result.status === "ok") setInfo(result.data);
    });
    return () => {
      live = false;
    };
  }, [gameId, open]);

  // A list of another game's mods means nothing here.
  useEffect(() => clear, [gameId, clear]);

  const setOpen = (next: boolean) => {
    if (!next) cancel();
    setOpenState(next);
  };

  const update = (changes: Partial<SearchForm>) =>
    setForm((previous) => ({ ...previous, ...changes }));

  const start = async () => {
    cancel();
    const id = crypto.randomUUID();
    current.current = id;
    setHits([]);
    setSummary(null);
    setSearching(true);
    const channel = new Channel<SearchEvent_Deserialize>();
    channel.onmessage = (event) => {
      if (current.current !== id) return;
      if (event.kind === "Hits") setHits((previous) => previous.concat(event.hits.map(withModId)));
      else {
        setSummary(event.summary);
        setSearching(false);
      }
    };
    const { scope, ...options } = form;
    const result = await commands.startFileSearch(
      gameId,
      id,
      scopeOf(scope, ready),
      options,
      channel,
    );
    if (result.status === "error" && current.current === id) {
      toast.error(describeError(result.error));
      setSearching(false);
    }
  };

  const report = (result: { status: "error"; error: Parameters<typeof describeError>[0] }) =>
    toast.error(describeError(result.error));

  const openFile = async (hit: SearchHit) => {
    const result = await commands.openSearchFile(gameId, hit.mod_id, hit.file);
    if (result.status === "error") report(result);
  };

  const revealFile = async (hit: SearchHit) => {
    const result = await commands.revealSearchFile(gameId, hit.mod_id, hit.file);
    if (result.status === "error") report(result);
  };

  const copyPath = async (hit: SearchHit) => {
    const result = await commands.searchFilePath(gameId, hit.mod_id, hit.file);
    if (result.status === "error") report(result);
    else await copyText(result.data, hit.file);
  };

  return {
    open,
    setOpen,
    info,
    form,
    update,
    hits,
    summary,
    searching,
    start: () => void start(),
    cancel,
    openFile: (hit: SearchHit) => void openFile(hit),
    revealFile: (hit: SearchHit) => void revealFile(hit),
    copyPath: (hit: SearchHit) => void copyPath(hit),
  };
}
