import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import {
  commands,
  type ToddsInfo_Serialize as ToddsInfo,
  type ToddsSettings_Serialize as ToddsSettings,
} from "@/bindings";
import { describeError } from "@/lib/messages";

/** todds' install state and options, with the actions Settings offers on them. */
export function useTodds() {
  const [info, setInfo] = useState<ToddsInfo | null>(null);
  const [options, setOptions] = useState<ToddsSettings | null>(null);
  const [busy, setBusy] = useState(false);

  const show = (next: ToddsInfo) => {
    setInfo(next);
    setOptions(next.settings);
  };

  useEffect(() => {
    let cancelled = false;
    void commands.toddsInfo().then((next) => {
      if (!cancelled) show(next);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  /** Runs a command that returns todds' new state, reporting its error, and its success if named. */
  const apply = async (
    run: () => ReturnType<typeof commands.installTodds>,
    done?: string,
  ): Promise<boolean> => {
    setBusy(true);
    const result = await run();
    setBusy(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    show(result.data);
    if (done) toast.success(done);
    return true;
  };

  const install = async () => {
    await apply(() => commands.installTodds(), t("textures.installed"));
  };
  /** Changes the options on screen only, for typing; `save` keeps them. */
  const edit = (patch: Partial<ToddsSettings>) =>
    setOptions((current) => current && { ...current, ...patch });
  /** Keeps the options on screen, with this change on top. */
  const save = async (patch: Partial<ToddsSettings> = {}) => {
    if (!options) return;
    const next = { ...options, ...patch };
    setOptions(next);
    if (!(await apply(() => commands.setToddsOptions(next)))) setOptions(options);
  };

  return { info, options, edit, busy, install, save };
}
