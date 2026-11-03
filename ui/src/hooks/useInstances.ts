import { useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";
import {
  commands,
  type Instance,
  type InstanceSummary_Serialize,
  type ListOrigin,
  type Seed,
} from "@/bindings";
import { gameOf } from "@/lib/games";
import { describeError } from "@/lib/messages";
import type { CommandError } from "@/lib/types";

type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: CommandError };
type Attempt = <T>(
  work: () => Promise<Outcome<T>>,
  done: (data: T) => void,
  fail?: (message: string) => void,
) => Promise<boolean>;

function useInstanceData(gameId: string, details: boolean) {
  const [instances, setInstances] = useState<Instance[]>([]);
  const [summaries, setSummaries] = useState<InstanceSummary_Serialize[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      const result = details
        ? await commands.listInstanceSummaries(gameId)
        : await commands.listInstances(gameId);
      if (cancelled) return;
      setLoading(false);
      if (result.status === "error") {
        setError(describeError(result.error));
        return;
      }
      setInstances(result.data);
      if (details) setSummaries(result.data as InstanceSummary_Serialize[]);
    };
    void load();
    const timer = details ? setInterval(() => void load(), 5_000) : undefined;
    return () => {
      if (timer !== undefined) clearInterval(timer);
      cancelled = true;
    };
  }, [gameId, version, details]);
  const reload = () => setVersion((current) => current + 1);
  return { instances, summaries, loading, error, setError, reload, version };
}

function attemptWith(setError: (message: string | null) => void): Attempt {
  return async (work, done, fail = setError) => {
    setError(null);
    const result = await work();
    if (result.status === "error") {
      fail(describeError(result.error));
      return false;
    }
    done(result.data);
    return true;
  };
}

type ActionsContext = {
  gameId: string;
  onSwitch: (key: string) => void;
  reload: () => void;
  attempt: Attempt;
};

function editingActions({ gameId, onSwitch, reload, attempt }: ActionsContext) {
  const create = (name: string, seed: Seed) =>
    attempt(
      () => commands.createInstance(gameId, name, seed),
      (made) => {
        toast.success(t("instances.created", { name: made.name }));
        onSwitch(made.key);
      },
    );
  /** Like `create`, with the list `origin` as the new instance's own; a cancelled file dialog creates none. */
  const createFromList = async (name: string, from: string, origin: ListOrigin) => {
    let created = false;
    await attempt(
      () => commands.createInstanceFromList(gameId, name, from, origin),
      (made) => {
        if (!made) return;
        created = true;
        toast.success(t("instances.created", { name: made.name }));
        onSwitch(made.key);
      },
    );
    return created;
  };
  const rename = (name: string, key = gameId) =>
    attempt(() => commands.renameInstance(key, name), reload);
  const remove = (key = gameId) =>
    attempt(
      () => commands.deleteInstance(key),
      () => (key === gameId ? onSwitch(gameOf(gameId)) : reload()),
    );
  return { create, createFromList, rename, remove };
}

function versionActions({ reload, attempt }: ActionsContext) {
  const separate = (key: string, folder: string, copyConfig: boolean) =>
    attempt(() => commands.separateInstance(key, folder, copyConfig), reload);
  return { separate };
}

function archiveActions({ gameId, onSwitch, attempt }: ActionsContext) {
  const backup = (key = gameId) =>
    attempt(
      () => commands.backupInstance(key),
      (path) => path && toast.success(t("instances.backedUp", { path })),
      toast.error,
    );
  const restore = () =>
    attempt(
      () => commands.restoreInstance(gameId),
      (made) => {
        if (!made) return;
        toast.success(t("instances.restored", { name: made.name }));
        onSwitch(made.key);
      },
      toast.error,
    );
  return { backup, restore };
}

function coverActions({ gameId, reload, attempt }: ActionsContext) {
  const setCover = (key: string) =>
    attempt(
      () => commands.setInstanceCover(key),
      (changed) => changed && reload(),
      toast.error,
    );
  const clearCover = (key: string) =>
    attempt(() => commands.clearInstanceCover(key), reload, toast.error);
  const reorder = (keys: string[]) =>
    attempt(() => commands.reorderInstances(gameId, keys), reload, toast.error);
  return { setCover, clearCover, reorder };
}

/** Lists a game's instances and shares the menu/card actions, with optional summaries. */
export function useInstances(gameId: string, onSwitch: (key: string) => void, details = false) {
  const { setError, ...data } = useInstanceData(gameId, details);
  const context = { gameId, onSwitch, reload: data.reload, attempt: attemptWith(setError) };
  return {
    ...data,
    current: data.instances.find((instance) => instance.key === gameId),
    clearError: () => setError(null),
    actions: {
      ...editingActions(context),
      ...versionActions(context),
      ...archiveActions(context),
      ...coverActions(context),
    },
  };
}

export type InstancesApi = ReturnType<typeof useInstances>;
