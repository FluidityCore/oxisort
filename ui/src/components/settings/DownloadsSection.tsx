import { useTranslation } from "react-i18next";

import { SettingToggle } from "@/components/settings/SettingToggle";
import { commands, type GameSettings_Serialize } from "@/bindings";
import { useSavedToggle } from "@/hooks/useSavedToggle";

type DownloadsSectionProps = { gameId: string; saved: GameSettings_Serialize };

/** Whether to offer installing the mod zips that appear in Downloads. Saved as it is toggled. */
export function DownloadsSection({ gameId, saved }: DownloadsSectionProps) {
  const { t } = useTranslation();
  const [offer, change] = useSavedToggle(saved.offer_downloads, (next) =>
    commands.setOfferDownloads(gameId, next),
  );

  return (
    <section aria-labelledby="settings-downloads" className="flex flex-col gap-2">
      <h3 id="settings-downloads" className="text-sm font-medium">
        {t("portal.offers.settings.title")}
      </h3>
      <SettingToggle
        label={t("portal.offers.settings.offer")}
        help={t("portal.offers.settings.help")}
        checked={offer}
        onChange={(next) => void change(next)}
      />
    </section>
  );
}
