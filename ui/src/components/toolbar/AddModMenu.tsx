import { useState } from "react";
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
  MenubarItem,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
} from "@/components/ui/menubar";
import { Input } from "@/components/ui/input";
import { useInstallMod, type InstallSource } from "@/hooks/useInstallMod";

/** The state of adding a mod: which source asks for an address, and the install itself. */
export function useAddMod(gameId: string, onInstalled: () => void) {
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
  return { source, value, busy, choose, submit, setValue, close: () => setSource(null) };
}

export type AddMod = ReturnType<typeof useAddMod>;

/** The ways to add a mod, as a submenu. */
export function AddModMenu({
  add,
  disabled,
  onGithub,
}: {
  add: AddMod;
  disabled: boolean;
  onGithub: (repo: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <MenubarSub>
      <MenubarSubTrigger disabled={disabled || add.busy}>
        {t("toolbar.addMod.label")}
      </MenubarSubTrigger>
      <MenubarSubContent>
        <MenubarItem onSelect={() => add.choose("file")}>{t("toolbar.addMod.zipFile")}</MenubarItem>
        <MenubarItem onSelect={() => add.choose("url")}>{t("toolbar.addMod.zipUrl")}</MenubarItem>
        <MenubarItem onSelect={() => add.choose("git")}>{t("toolbar.addMod.git")}</MenubarItem>
        <MenubarItem onSelect={() => onGithub("")}>{t("github.menu.release")}</MenubarItem>
      </MenubarSubContent>
    </MenubarSub>
  );
}

/** Asks for the address of the mod to add. It lives outside the menu, which closes on selection. */
export function AddModDialog({ add, onGithub }: { add: AddMod; onGithub: (repo: string) => void }) {
  return (
    <AddUrlDialog
      onGithub={(repo) => {
        add.close();
        onGithub(repo);
      }}
      source={add.source}
      value={add.value}
      busy={add.busy}
      onValue={add.setValue}
      onClose={add.close}
      onSubmit={add.submit}
    />
  );
}

type AddUrlDialogProps = {
  source: InstallSource | null;
  value: string;
  busy: boolean;
  onValue: (value: string) => void;
  onClose: () => void;
  onSubmit: () => void;
  /** Offers the releases of the GitHub repository the address names. */
  onGithub: (repo: string) => void;
};

const GITHUB_REPO = /^https?:\/\/(www\.)?github\.com\/[^/\s]+\/[^/\s]+/i;

function AddUrlDialog(props: AddUrlDialogProps) {
  const { source, value, busy, onValue, onClose, onSubmit, onGithub } = props;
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
          {GITHUB_REPO.test(value.trim()) && (
            <Button variant="outline" onClick={() => onGithub(value.trim())}>
              {t("github.menu.chooseRelease")}
            </Button>
          )}
          <Button disabled={busy || !value.trim()} onClick={onSubmit}>
            {t("toolbar.addMod.install")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
