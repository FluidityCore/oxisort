import { t } from "i18next";
import { useEffect, useState, useSyncExternalStore } from "react";
import { toast } from "sonner";

import { commands, type AppSettings_Serialize as AppSettings } from "@/bindings";
import { describeError } from "@/lib/messages";

let configured = false;
let loaded = false;
const listeners = new Set<() => void>();

function publish(next: boolean) {
  configured = next;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/**
 * Whether a text editor is set up. Shared, so the menus that offer to open
 * something in it follow the Settings as soon as they save.
 */
export function useEditorConfigured(): boolean {
  useEffect(() => {
    if (loaded) return;
    loaded = true;
    void commands.getAppSettings().then((settings) => publish(settings.editor_path !== null));
  }, []);
  return useSyncExternalStore(subscribe, () => configured);
}

/** Opens a mod's folder or a log in the text editor, reporting a failure. */
export function useOpenInEditor(gameId: string) {
  const report = (result: Awaited<ReturnType<typeof commands.openLogInEditor>>) => {
    if (result.status === "error") toast.error(describeError(result.error));
  };
  return {
    openMod: async (modId: string) => report(await commands.openModInEditor(gameId, modId)),
    openLog: async (name: string) => report(await commands.openLogInEditor(gameId, name)),
  };
}

/** The editor fields of the Settings, starting from the saved ones, with the actions on them. */
export function useEditorSettings() {
  const [path, setPath] = useState("");
  const [args, setArgs] = useState("");
  const [ready, setReady] = useState(false);

  const show = (settings: AppSettings) => {
    setPath(settings.editor_path ?? "");
    setArgs(settings.editor_args);
    publish(settings.editor_path !== null);
  };

  useEffect(() => {
    void commands.getAppSettings().then((settings) => {
      show(settings);
      setReady(true);
    });
  }, []);

  const pick = async () => {
    const result = await commands.pickEditorProgram();
    if (result.status === "error") toast.error(describeError(result.error));
    else if (result.data !== null) {
      setPath(result.data);
      await save(result.data);
    }
  };

  /** Keeps the editor typed; only removing it is announced, since every other save is silent. */
  const save = async (nextPath: string | null = path.trim() || null) => {
    const result = await commands.setExternalEditor(nextPath, args);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    show(result.data);
    if (nextPath === null) toast.success(t("editor.cleared"));
  };

  return { path, setPath, args, setArgs, ready, pick, save };
}
