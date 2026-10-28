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

  /** Runs a command that returns todds' new state, reporting its error. */
  const apply = async (
    run: () => ReturnType<typeof commands.installTodds>,
    done: string,
  ): Promise<void> => {
    setBusy(true);
    const result = await run();
    setBusy(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    show(result.data);
    toast.success(done);
  };

  const install = () => apply(() => commands.installTodds(), t("textures.installed"));
  const change = (patch: Partial<ToddsSettings>) =>
    setOptions((current) => current && { ...current, ...patch });
  const save = async () => {
    if (options) await apply(() => commands.setToddsOptions(options), t("textures.optionsSaved"));
  };

  return { info, options, change, busy, install, save };
}
