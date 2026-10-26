import { t } from "i18next";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { applyLanguage } from "@/i18n";

/** The saved language choice (`null` follows the system's) and a way to change it. */
export function useLanguage() {
  const [choice, setChoice] = useState<string | null>(null);

  useEffect(() => {
    void commands.getAppSettings().then((settings) => setChoice(settings.language));
  }, []);

  const change = async (next: string | null) => {
    const result = await commands.setLanguage(next);
    if (result.status === "error") {
      toast.error(t("language.saveError"));
      return;
    }
    setChoice(result.data.language);
    await applyLanguage(result.data.language);
  };

  return { choice, change };
}
