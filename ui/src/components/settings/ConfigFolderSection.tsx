import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { DetectedPath } from "@/components/settings/DetectedPath";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { describeError } from "@/lib/messages";

type ConfigFolderSectionProps = {
  gameId: string;
  /** The folder saved so far; empty means the game's own. */
  saved: string;
  /** The config folder the game uses by default, shown while nothing is saved. */
  detected: string | null;
  /** Called after the setting changed, so the caller can rescan. */
  onSaved: () => void;
};

/** Lets an instance read and write the game's config (e.g. its active mod list) in its own folder. */
export function ConfigFolderSection({
  gameId,
  saved,
  detected,
  onSaved,
}: ConfigFolderSectionProps) {
  const { t } = useTranslation();
  const [folder, setFolder] = useState(saved);
  const apply = async (configDir: string | null) => {
    const result = await commands.setConfigDir(gameId, configDir);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    toast.success(t(configDir ? "settings.configFolder.saved" : "settings.configFolder.cleared"));
    onSaved();
  };
  return (
    <section aria-labelledby="settings-config-folder" className="flex flex-col gap-2">
      <h3 id="settings-config-folder" className="text-sm font-medium">
        {t("settings.configFolder.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("settings.configFolder.description")}</p>
      {saved === "" && <DetectedPath path={detected} />}
      <Input
        value={folder}
        onChange={(e) => setFolder(e.target.value)}
        placeholder={t("settings.configFolder.placeholder")}
        aria-label={t("settings.configFolder.title")}
      />
      <div className="flex flex-wrap justify-end gap-2">
        <Button variant="outline" onClick={() => void apply(null)}>
          {t("settings.configFolder.auto")}
        </Button>
        <Button onClick={() => void apply(folder.trim() || null)}>
          {t("settings.configFolder.save")}
        </Button>
      </div>
    </section>
  );
}
