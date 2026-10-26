import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import { commands, type CommunityRulesSource } from "@/bindings";
import { describeError } from "@/lib/messages";

export function useCommunityRulesSource(
  gameId: string,
  saved: CommunityRulesSource,
  onSaved: () => void,
) {
  const [kind, setKind] = useState<CommunityRulesSource["kind"]>(saved.kind);
  const [value, setValue] = useState(saved.kind === "default" ? "" : saved.value);
  const [error, setError] = useState<string | null>(null);

  const save = async () => {
    setError(null);
    const source: CommunityRulesSource =
      kind === "default" ? { kind } : { kind, value: value.trim() };
    const result = await commands.setCommunityRulesSource(gameId, source);
    if (result.status === "error") {
      setError(describeError(result.error));
      return;
    }
    toast.success(t("rules.community.sourceSaved"));
    onSaved();
  };

  return { kind, setKind, value, setValue, error, setError, save };
}
