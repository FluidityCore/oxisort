import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands, type GameSettings_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { describeError } from "@/lib/messages";
import { BACKUP_KEEP, BACKUP_MAX_KEEP, BACKUP_MAX_SAVES, BACKUP_SAVES } from "@/lib/savesBackup";

type SavesBackupSectionProps = { gameId: string; saved: GameSettings_Serialize };

type Backup = { enabled: boolean; saves: number; keep: number };

/** The daily backup of the saves. Saved as it is toggled and when a number field loses focus. */
export function SavesBackupSection({ gameId, saved }: SavesBackupSectionProps) {
  const { t } = useTranslation();
  const [backup, setBackup] = useState<Backup>({
    enabled: saved.backup_saves,
    saves: saved.backup_saves_count ?? BACKUP_SAVES,
    keep: saved.backup_saves_keep ?? BACKUP_KEEP,
  });

  const save = async (next: Backup) => {
    const result = await commands.setSavesBackup(gameId, next.enabled, next.saves, next.keep);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return false;
    }
    setBackup(next);
    return true;
  };
  const openFolder = async () => {
    const result = await commands.openSavesBackups(gameId);
    if (result.status === "error") toast.error(describeError(result.error));
  };

  return (
    <section aria-labelledby="settings-saves-backup" className="flex flex-col gap-2">
      <h3 id="settings-saves-backup" className="text-sm font-medium">
        {t("savesBackup.title")}
      </h3>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={backup.enabled}
          onCheckedChange={(next) => void save({ ...backup, enabled: next === true })}
        />
        {t("savesBackup.enable")}
      </label>
      <div className="flex flex-wrap gap-4">
        <CountField
          label={t("savesBackup.saves")}
          value={backup.saves}
          max={BACKUP_MAX_SAVES}
          onCommit={(saves) => save({ ...backup, saves })}
        />
        <CountField
          label={t("savesBackup.keep")}
          value={backup.keep}
          max={BACKUP_MAX_KEEP}
          onCommit={(keep) => save({ ...backup, keep })}
        />
      </div>
      <p className="text-sm text-muted-foreground">{t("savesBackup.help")}</p>
      <div className="flex justify-end">
        <Button variant="outline" onClick={() => void openFolder()}>
          {t("savesBackup.openFolder")}
        </Button>
      </div>
    </section>
  );
}

type CountFieldProps = {
  label: string;
  value: number;
  max: number;
  /** Saves a new count; resolves to whether it was kept. */
  onCommit: (value: number) => Promise<boolean>;
};

/** A whole number of at least 1, committed when the field loses focus or on Enter. */
function CountField({ label, value, max, onCommit }: CountFieldProps) {
  const [text, setText] = useState(String(value));

  const commit = async () => {
    const typed = Number.parseInt(text, 10);
    const next = Math.min(typed, max);
    const keep = !Number.isNaN(next) && next >= 1 && next !== value && (await onCommit(next));
    setText(String(keep ? next : value));
  };

  return (
    <label className="flex items-center gap-2 text-sm">
      {label}
      <Input
        type="number"
        min={1}
        max={max}
        className="w-24"
        value={text}
        onChange={(event) => setText(event.target.value)}
        onBlur={() => void commit()}
        onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
      />
    </label>
  );
}
