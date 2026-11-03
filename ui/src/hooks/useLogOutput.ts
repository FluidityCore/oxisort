import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { exportText, type LogLine } from "@/lib/logLines";
import { describeError } from "@/lib/messages";

const TIMES_KEY = "oxisort.logTimes";

function savedTimes(): boolean {
  try {
    return localStorage.getItem(TIMES_KEY) === "true";
  } catch {
    return false;
  }
}

/** Whether lines show their time (remembered), and saving or copying the lines shown now. */
export function useLogOutput(shown: LogLine[]) {
  const [times, setTimes] = useState(savedTimes);
  const toggleTimes = () => {
    setTimes(!times);
    try {
      localStorage.setItem(TIMES_KEY, String(!times));
    } catch {
      // Not remembered this time; the toggle still works.
    }
  };
  const save = async () => {
    const result = await commands.exportLogLines(exportText(shown, times));
    if (result.status === "error") toast.error(describeError(result.error));
    else if (result.data) toast.success(t("log.export.saved", { path: result.data }));
  };
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(exportText(shown, times));
      toast.success(t("log.export.copied"));
    } catch {
      toast.error(t("app.clipboard.failed"));
    }
  };
  return { times, toggleTimes, save, copy, empty: shown.length === 0 };
}

export type LogOutput = ReturnType<typeof useLogOutput>;
