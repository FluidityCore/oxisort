import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { commands } from "@/bindings";
import { gameOf } from "@/lib/games";

/** "Game · Instance" for the instance `key` names, loaded while `enabled`; null until known. */
export function useInstanceTitle(key: string, enabled: boolean): string | null {
  const { t } = useTranslation();
  const [names, setNames] = useState<{ game: string; instance: string } | null>(null);
  useEffect(() => {
    if (!enabled) return;
    void Promise.all([commands.gameInfo(gameOf(key)), commands.listInstances(key)]).then(
      ([game, instances]) => {
        if (game.status === "error" || instances.status === "error") return;
        const found = instances.data.find((instance) => instance.key === key);
        const instance = !found || found.is_default ? t("instances.default") : found.name;
        setNames({ game: game.data.name, instance });
      },
    );
  }, [key, enabled, t]);
  return names && `${names.game} · ${names.instance}`;
}
