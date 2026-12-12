import { useRef, useState } from "react";

import { commands, type CommandError, type OtherList_Serialize } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ModsById } from "@/lib/types";
import { listToSave, type ReadyState } from "@/state/modListReducer";

/** Loading a save's or server's list into the editor, or writing the editor's list into it. */
export type PickerMode = "import" | "saveInto";

/** A command's answer: still coming, its data, or why it failed. */
export type Loaded<T> =
  { status: "loading" } | { status: "ok"; data: T } | { status: "error"; message: string };

const LOADING = { status: "loading" } as const;

function loaded<T>(
  result: { status: "ok"; data: T } | { status: "error"; error: CommandError },
): Loaded<T> {
  return result.status === "ok"
    ? { status: "ok", data: result.data }
    : { status: "error", message: describeError(result.error) };
}

type PickerActions = {
  importOther: (path: string) => Promise<void>;
  saveInto: (path: string) => Promise<void>;
};

/**
 * Picks one of the game's saves or servers and shows how its list differs
 * from the editor's before importing it or writing into it.
 */
export function useOtherListPicker(
  gameId: string,
  ready: ReadyState | null,
  actions: PickerActions,
) {
  const [open, setOpen] = useState(false);
  const [mode, setMode] = useState<PickerMode>("saveInto");
  const data = usePickerData(gameId);

  const show = (next: PickerMode) => {
    setMode(next);
    setOpen(true);
    return data.load();
  };

  const confirm = () => {
    if (!data.picked) return;
    setOpen(false);
    void (mode === "import" ? actions.importOther : actions.saveInto)(data.picked.path);
  };

  return {
    ...data,
    open,
    close: () => setOpen(false),
    mode,
    show,
    confirm,
    ...editorList(mode, ready),
  };
}

/** The saves and servers, and the list of the one picked. */
function usePickerData(gameId: string) {
  const [lists, setLists] = useState<Loaded<OtherList_Serialize[]>>(LOADING);
  const [picked, setPicked] = useState<OtherList_Serialize | null>(null);
  const [mods, setMods] = useState<Loaded<string[]>>(LOADING);
  // Answers to an older request (another pick, an earlier opening) are dropped.
  const latest = useRef(0);

  const load = async () => {
    const request = ++latest.current;
    setPicked(null);
    setLists(LOADING);
    const result = await commands.otherLists(gameId);
    if (request === latest.current) setLists(loaded(result));
  };

  const pick = async (list: OtherList_Serialize) => {
    const request = ++latest.current;
    setPicked(list);
    setMods(LOADING);
    const result = await commands.otherListMods(gameId, list.path);
    if (request === latest.current) setMods(loaded(result));
  };

  return { lists, picked, mods, load, pick };
}

/** The editor's list as each mode compares it: what saving would write, or what an import replaces. */
function editorList(
  mode: PickerMode,
  ready: ReadyState | null,
): { current: string[]; installed: ModsById } {
  if (!ready) return { current: [], installed: {} };
  return { current: mode === "import" ? listToSave(ready) : ready.active, installed: ready.mods };
}

export type OtherListPicker = ReturnType<typeof useOtherListPicker>;
