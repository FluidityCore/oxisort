import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { ConfirmAction } from "@/components/settings/ConfirmAction";
import { SettingToggle } from "@/components/settings/SettingToggle";
import { Input } from "@/components/ui/input";
import { useSteamCmd } from "@/hooks/useSteamCmd";

/** Installs SteamCMD, which downloads Workshop mods without the Steam client, and sets it up. */
export function SteamCmdSection() {
  const { t } = useTranslation();
  const { info, folder, setFolder, validate, busy, install, save, clearCache } = useSteamCmd();
  return (
    <section aria-labelledby="settings-steamcmd" className="flex flex-col gap-2">
      <h3 id="settings-steamcmd" className="text-sm font-medium">
        SteamCMD
      </h3>
      <p className="text-sm text-muted-foreground">{t("settings.steamcmd.description")}</p>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm" data-testid="steamcmd-status">
          {info === null
            ? t("settings.steamcmd.checking")
            : info.installed
              ? t("settings.steamcmd.installed")
              : t("settings.steamcmd.notInstalled")}
        </p>
        <div className="flex flex-wrap gap-2">
          {info?.installed && (
            <ConfirmAction
              label={t("settings.steamcmd.clearCache")}
              title={t("settings.steamcmd.clearCacheConfirmTitle")}
              body={t("settings.steamcmd.clearCacheConfirmBody")}
              disabled={busy}
              onConfirm={() => void clearCache()}
            />
          )}
          <Button variant="outline" onClick={() => void install()} disabled={info === null || busy}>
            {busy && <LoaderCircle className="animate-spin" />}
            {info?.installed ? t("settings.steamcmd.reinstall") : t("settings.steamcmd.install")}
          </Button>
        </div>
      </div>
      <Input
        value={folder}
        onChange={(e) => setFolder(e.target.value)}
        onBlur={() => void save()}
        placeholder={info?.folder ?? t("settings.steamcmd.folder")}
        aria-label={t("settings.steamcmd.folder")}
      />
      <p className="text-sm text-muted-foreground">{t("settings.steamcmd.folderHelp")}</p>
      <SettingToggle
        label={t("settings.steamcmd.validate")}
        checked={validate}
        onChange={(next) => void save(next)}
      />
    </section>
  );
}
