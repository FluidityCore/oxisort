import { useState } from "react";
import {
  ClipboardCopy,
  FileDown,
  FilePlus,
  FileUp,
  History,
  Link,
  MoreHorizontal,
  Share2,
} from "lucide-react";

import type { SharedList } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

type ListFileButtonsProps = {
  disabled: boolean;
  onImport: () => void;
  onAppend: () => void;
  onExport: () => void;
  onCopy: () => void;
  onHistory: () => void;
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
};

/** Actions for importing and sharing mod lists. */
export function ListFileButtons(props: ListFileButtonsProps) {
  return (
    <>
      <Button variant="outline" size="sm" onClick={props.onImport} disabled={props.disabled}>
        <FileUp /> Import
      </Button>
      <Button variant="outline" size="sm" onClick={props.onExport} disabled={props.disabled}>
        <FileDown /> Export
      </Button>
      <LinkActions {...props} />
      <Button variant="outline" size="sm" onClick={props.onHistory} disabled={props.disabled}>
        <History /> History
      </Button>
    </>
  );
}

function useLinkActions(props: ListFileButtonsProps) {
  const [importOpen, setImportOpen] = useState(false);
  const [shareOpen, setShareOpen] = useState(false);
  const [link, setLink] = useState("");
  const [shared, setShared] = useState<SharedList | null>(null);
  const [busy, setBusy] = useState(false);
  const importLink = async () => {
    setBusy(true);
    try {
      if (await props.onImportLink(link)) setImportOpen(false);
    } finally {
      setBusy(false);
    }
  };
  const share = async () => {
    setBusy(true);
    try {
      const result = await props.onShareRentry();
      if (result) {
        setShared(result);
        setShareOpen(true);
      }
    } finally {
      setBusy(false);
    }
  };
  return {
    importOpen,
    setImportOpen,
    shareOpen,
    setShareOpen,
    link,
    setLink,
    shared,
    busy,
    importLink,
    share,
  };
}

function LinkActions(props: ListFileButtonsProps) {
  const actions = useLinkActions(props);
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            disabled={props.disabled}
            aria-label="More list actions"
          >
            <MoreHorizontal />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onSelect={props.onAppend}>
            <FilePlus /> Append from file
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={props.onCopy}>
            <ClipboardCopy /> Copy to clipboard
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => actions.setImportOpen(true)}>
            <Link /> Import from link…
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => void actions.share()}>
            <Share2 /> Share on Rentry
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <ImportLinkDialog actions={actions} />
      <SharedLinkDialog actions={actions} />
    </>
  );
}

type LinkActionsState = ReturnType<typeof useLinkActions>;

function ImportLinkDialog({ actions }: { actions: LinkActionsState }) {
  return (
    <Dialog open={actions.importOpen} onOpenChange={actions.setImportOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Import from link</DialogTitle>
          <DialogDescription>
            Paste a Rentry list or Steam Workshop collection link or collection ID.
          </DialogDescription>
        </DialogHeader>
        <form
          onSubmit={(event) => {
            event.preventDefault();
            void actions.importLink();
          }}
        >
          <Input
            aria-label="List link"
            value={actions.link}
            onChange={(event) => actions.setLink(event.target.value)}
            autoFocus
          />
          <DialogFooter className="mt-4">
            <Button type="submit" disabled={actions.busy || !actions.link.trim()}>
              Import
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function SharedLinkDialog({ actions }: { actions: LinkActionsState }) {
  return (
    <Dialog open={actions.shareOpen} onOpenChange={actions.setShareOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Shared on Rentry</DialogTitle>
          <DialogDescription>
            Save the edit code if you need to edit this list later.
          </DialogDescription>
        </DialogHeader>
        {actions.shared && (
          <div className="space-y-3 text-sm">
            <p className="break-all" data-testid="shared-rentry-url">
              {actions.shared.url}
            </p>
            <p>
              Edit code: <code>{actions.shared.edit_code}</code>
            </p>
            <Button onClick={() => void navigator.clipboard.writeText(actions.shared?.url ?? "")}>
              Copy URL
            </Button>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
