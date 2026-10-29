import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { copyText } from "@/lib/clipboard";
import { describeError } from "@/lib/messages";

type Step = { name: "idle" } | { name: "confirm" } | { name: "uploading" };

/**
 * Uploading the log to a third-party service: asks first, then uploads,
 * copies the link and keeps it to show.
 */
export function useLogUpload(gameId: string, name: string | null) {
  const [step, setStep] = useState<Step>({ name: "idle" });
  const [url, setUrl] = useState<string | null>(null);

  const upload = async () => {
    if (name === null) return;
    setStep({ name: "uploading" });
    const result = await commands.uploadLog(gameId, name);
    setStep({ name: "idle" });
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    setUrl(result.data);
    await copyText(result.data, t("log.upload.linkName"));
  };

  return {
    confirming: step.name === "confirm",
    uploading: step.name === "uploading",
    url,
    ask: () => setStep({ name: "confirm" }),
    cancel: () => setStep({ name: "idle" }),
    confirm: () => void upload(),
    closeUrl: () => setUrl(null),
  };
}
