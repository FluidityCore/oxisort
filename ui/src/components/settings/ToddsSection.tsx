import { t } from "i18next";
import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import type { ToddsSettings_Serialize as ToddsSettings } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { useTodds } from "@/hooks/useTodds";

/** Installs todds, which converts mod textures to DDS, and sets it up. */
export function ToddsSection() {
  useTranslation();
  const { info, options, change, busy, install, save } = useTodds();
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
      <ToddsOptions options={options} change={change} />
      <div className="flex justify-end">
        <Button onClick={() => void save()} disabled={options === null || busy}>
          {t("settings.todds.save")}
        </Button>
      </div>
    </section>
  );
}

type OptionsProps = {
  options: ToddsSettings | null;
  change: (patch: Partial<ToddsSettings>) => void;
};

const TOGGLES = [
  ["overwrite", "overwrite"],
  ["dry_run", "dryRun"],
  ["delete_orphans_on_start", "deleteOrphans"],
  ["run_before_launch", "runBeforeLaunch"],
] as const;

function ToddsOptions({ options, change }: OptionsProps) {
  if (options === null) return null;
  return (
    <>
      {TOGGLES.map(([field, key]) => (
        <label key={field} className="flex items-center gap-2 text-sm">
          <Checkbox
            checked={options[field]}
            onCheckedChange={(next) => change({ [field]: next === true })}
          />
          {t(`settings.todds.${key}`)}
        </label>
      ))}
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={options.use_custom_preset}
          onCheckedChange={(next) => change({ use_custom_preset: next === true })}
        />
        {t("settings.todds.customPreset")}
      </label>
      <Input
        aria-label={t("settings.todds.customArgs")}
        placeholder="-f BC7 -ss Textures -o"
        value={options.custom_args}
        disabled={!options.use_custom_preset}
        onChange={(event) => change({ custom_args: event.target.value })}
      />
      <p className="text-xs text-muted-foreground">{t("settings.todds.customHelp")}</p>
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
