import { useState } from "react";
import { Plus } from "lucide-react";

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
            <Plus /> Add mod…
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuItem onSelect={() => choose("file")}>Zip file</DropdownMenuItem>
          <DropdownMenuItem onSelect={() => choose("url")}>Zip URL</DropdownMenuItem>
          <DropdownMenuItem onSelect={() => choose("git")}>Git repository</DropdownMenuItem>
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
  return (
    <Dialog
      open={source !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{source === "git" ? "Add Git repository" : "Add zip URL"}</DialogTitle>
          <DialogDescription>Enter an HTTP or HTTPS URL for the mod.</DialogDescription>
        </DialogHeader>
        <Input
          aria-label="Mod URL"
          value={value}
          onChange={(event) => onValue(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") onSubmit();
          }}
        />
        <DialogFooter>
          <Button disabled={busy || !value.trim()} onClick={onSubmit}>
            Install
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
