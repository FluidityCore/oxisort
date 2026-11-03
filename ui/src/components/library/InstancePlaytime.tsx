import { useTranslation } from "react-i18next";
import type { InstanceSummary_Serialize } from "@/bindings";
import { playedAgo, playDuration } from "@/lib/playtime";

export function InstancePlaytime({ instance }: { instance: InstanceSummary_Serialize }) {
  const { t, i18n } = useTranslation();
  return instance.last_played === null
    ? t("instances.neverPlayed")
    : t("instances.played", {
        when: playedAgo(instance.last_played, i18n.language),
        duration: playDuration(instance.played_seconds, i18n.language),
      });
}
