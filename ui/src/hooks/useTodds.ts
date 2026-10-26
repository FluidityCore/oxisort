import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands, type ToddsInfo } from "@/bindings";
import { describeError } from "@/lib/messages";

/** todds' install state and options, with the actions Settings offers on them. */
export function useTodds() {
  const [info, setInfo] = useState<ToddsInfo | null>(null);
  const [overwrite, setOverwrite] = useState(false);
  const [dryRun, setDryRun] = useState(false);
  const [busy, setBusy] = useState(false);

  const show = (next: ToddsInfo) => {
    setInfo(next);
    setOverwrite(next.overwrite);
    setDryRun(next.dry_run);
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
  const save = () =>
    apply(() => commands.setToddsOptions(overwrite, dryRun), t("textures.optionsSaved"));

  return { info, overwrite, setOverwrite, dryRun, setDryRun, busy, install, save };
}
