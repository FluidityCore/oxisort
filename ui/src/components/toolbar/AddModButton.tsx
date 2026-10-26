import { useState } from "react";
import { Plus } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { useInstallMod, type InstallSource } from "@/hooks/useInstallMod";

type Props = { gameId: string; disabled: boolean; onInstalled: () => void };

export function AddModButton({ gameId, disabled, onInstalled }: Props) {
  const { t } = useTranslation();
  const [source, setSource] = useState<InstallSource | null>(null);
  const [value, setValue] = useState("");
  const { busy, install } = useInstallMod(gameId, onInstalled);
  const choose = (next: InstallSource) => {
    if (next === "file") void install("file");
    else {
      setSource(next);
      setValue("");
    }
  };
  const submit = async () => {
    if (source && (await install(source, value))) setSource(null);
  };
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="outline" size="sm" disabled={disabled || busy}>
            <Plus /> {t("toolbar.addMod.label")}
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuItem onSelect={() => choose("file")}>
            {t("toolbar.addMod.zipFile")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => choose("url")}>
            {t("toolbar.addMod.zipUrl")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => choose("git")}>
            {t("toolbar.addMod.git")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <AddUrlDialog
        source={source}
        value={value}
        busy={busy}
        onValue={setValue}
        onClose={() => setSource(null)}
        onSubmit={submit}
      />
    </>
  );
}

type AddUrlDialogProps = {
  source: InstallSource | null;
  value: string;
  busy: boolean;
  onValue: (value: string) => void;
  onClose: () => void;
  onSubmit: () => void;
};

function AddUrlDialog({ source, value, busy, onValue, onClose, onSubmit }: AddUrlDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog
      open={source !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {source === "git" ? t("toolbar.addMod.addGit") : t("toolbar.addMod.addZipUrl")}
          </DialogTitle>
          <DialogDescription>{t("toolbar.addMod.urlHelp")}</DialogDescription>
        </DialogHeader>
        <Input
          aria-label={t("toolbar.addMod.urlLabel")}
          value={value}
          onChange={(event) => onValue(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") onSubmit();
          }}
        />
        <DialogFooter>
          <Button disabled={busy || !value.trim()} onClick={onSubmit}>
            {t("toolbar.addMod.install")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
