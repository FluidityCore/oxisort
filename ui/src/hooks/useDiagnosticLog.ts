import { useEffect, useState } from "react";
import { t } from "i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Whether the diagnostic log is on, and how to turn it on or off. It applies at once. */
export function useDiagnosticLog() {
  const [enabled, setEnabled] = useState(false);
  useEffect(() => {
    void commands.getAppSettings().then((settings) => setEnabled(settings.diagnostic_log));
  }, []);
  const save = async (next: boolean) => {
    const result = await commands.setDiagnosticLog(next);
    if (result.status === "ok") setEnabled(result.data.diagnostic_log);
    else toast.error(t("settings.diagnosticLog.failed", { message: describeError(result.error) }));
  };
  return { enabled, save };
}
