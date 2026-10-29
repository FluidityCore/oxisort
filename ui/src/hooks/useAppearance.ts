import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { applyAppearance, DEFAULT_APPEARANCE, normalizeAppearance } from "@/lib/appearance";
import type { Appearance } from "@/lib/appearance";

/** The saved appearance and a way to change one part of it; changes show up at once. */
export function useAppearance() {
  const [appearance, setAppearance] = useState<Appearance>(DEFAULT_APPEARANCE);

  useEffect(() => {
    void commands
      .getAppSettings()
      .then((settings) => setAppearance(normalizeAppearance(settings.appearance)));
  }, []);

  const change = async (patch: Partial<Appearance>) => {
    const next = { ...appearance, ...patch };
    const result = await commands.setAppearance(next);
    if (result.status === "error") {
      toast.error(t("appearance.saveError"));
      return;
    }
    const saved = normalizeAppearance(result.data.appearance);
    setAppearance(saved);
    applyAppearance(saved);
  };

  return { appearance, change };
}
