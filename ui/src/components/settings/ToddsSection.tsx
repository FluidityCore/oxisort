import { t } from "i18next";
import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useTodds } from "@/hooks/useTodds";

/** Installs todds, which converts mod textures to DDS, and sets it up. */
export function ToddsSection() {
  useTranslation();
  const { info, overwrite, setOverwrite, dryRun, setDryRun, busy, install, save } = useTodds();
  return (
    <section aria-labelledby="settings-todds" className="flex flex-col gap-2">
      <h3 id="settings-todds" className="text-sm font-medium">
        {t("settings.todds.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("settings.todds.description")}</p>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm" data-testid="todds-status">
          {describe(info)}
        </p>
        <Button variant="outline" onClick={() => void install()} disabled={info === null || busy}>
          {busy && <LoaderCircle className="animate-spin" />}
          {info?.installed ? t("settings.todds.reinstall") : t("settings.todds.install")}
        </Button>
      </div>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={overwrite} onCheckedChange={(next) => setOverwrite(next === true)} />
        {t("settings.todds.overwrite")}
      </label>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={dryRun} onCheckedChange={(next) => setDryRun(next === true)} />
        {t("settings.todds.dryRun")}
      </label>
      <div className="flex justify-end">
        <Button onClick={() => void save()} disabled={info === null || busy}>
          {t("settings.todds.save")}
        </Button>
      </div>
    </section>
  );
}

function describe(info: ReturnType<typeof useTodds>["info"]): string {
  if (info === null) return t("settings.todds.checking");
  if (!info.installed) return t("settings.todds.notInstalled");
  return info.version
    ? t("settings.todds.installedVersion", { version: info.version })
    : t("settings.todds.installed");
}
