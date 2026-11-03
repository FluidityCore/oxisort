import { t } from "i18next";
import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { AdvancedOptions } from "@/components/settings/AdvancedOptions";
import { SettingToggle } from "@/components/settings/SettingToggle";
import { Input } from "@/components/ui/input";
import { useTodds } from "@/hooks/useTodds";

/** Installs todds, which converts mod textures to DDS, and sets it up. */
export function ToddsSection() {
  useTranslation();
  const { info, options, edit, busy, install, save } = useTodds();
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
      <ToddsOptions options={options} edit={edit} save={save} />
    </section>
  );
}

type OptionsProps = Pick<ReturnType<typeof useTodds>, "options" | "edit" | "save">;

const TOGGLES = [
  ["overwrite", "overwrite"],
  ["dry_run", "dryRun"],
  ["delete_orphans_on_start", "deleteOrphans"],
  ["run_before_launch", "runBeforeLaunch"],
] as const;

function ToddsOptions({ options, edit, save }: OptionsProps) {
  if (options === null) return null;
  return (
    <>
      {TOGGLES.map(([field, key]) => (
        <SettingToggle
          key={field}
          label={t(`settings.todds.${key}`)}
          checked={options[field]}
          onChange={(next) => void save({ [field]: next })}
        />
      ))}
      <AdvancedOptions>
        <SettingToggle
          label={t("settings.todds.customPreset")}
          checked={options.use_custom_preset}
          onChange={(next) => void save({ use_custom_preset: next })}
        />
        <Input
          aria-label={t("settings.todds.customArgs")}
          placeholder="-f BC7 -ss Textures -o"
          value={options.custom_args}
          onChange={(event) => edit({ custom_args: event.target.value })}
          onBlur={() => void save()}
        />
        <p className="text-sm text-muted-foreground">{t("settings.todds.customHelp")}</p>
      </AdvancedOptions>
    </>
  );
}

function describe(info: ReturnType<typeof useTodds>["info"]): string {
  if (info === null) return t("settings.todds.checking");
  if (!info.installed) return t("settings.todds.notInstalled");
  return info.version
    ? t("settings.todds.installedVersion", { version: info.version })
    : t("settings.todds.installed");
}
