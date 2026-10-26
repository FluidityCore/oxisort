import { useState } from "react";
import { useTranslation } from "react-i18next";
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
  const { t } = useTranslation();
  return (
    <>
      <Button variant="outline" size="sm" onClick={props.onImport} disabled={props.disabled}>
        <FileUp /> {t("toolbar.list.import")}
      </Button>
      <Button variant="outline" size="sm" onClick={props.onExport} disabled={props.disabled}>
        <FileDown /> {t("toolbar.list.export")}
      </Button>
      <LinkActions {...props} />
      <Button variant="outline" size="sm" onClick={props.onHistory} disabled={props.disabled}>
        <History /> {t("toolbar.list.history")}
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
  const { t } = useTranslation();
  const actions = useLinkActions(props);
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            variant="outline"
            size="sm"
            disabled={props.disabled}
            aria-label={t("toolbar.list.more")}
          >
            <MoreHorizontal />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onSelect={props.onAppend}>
            <FilePlus /> {t("toolbar.list.append")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={props.onCopy}>
            <ClipboardCopy /> {t("toolbar.list.copy")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => actions.setImportOpen(true)}>
            <Link /> {t("toolbar.list.importLink")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => void actions.share()}>
            <Share2 /> {t("toolbar.list.share")}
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
  const { t } = useTranslation();
  return (
    <Dialog open={actions.importOpen} onOpenChange={actions.setImportOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("toolbar.list.importLinkTitle")}</DialogTitle>
          <DialogDescription>{t("toolbar.list.importLinkHelp")}</DialogDescription>
        </DialogHeader>
        <form
          onSubmit={(event) => {
            event.preventDefault();
            void actions.importLink();
          }}
        >
          <Input
            aria-label={t("toolbar.list.linkLabel")}
            value={actions.link}
            onChange={(event) => actions.setLink(event.target.value)}
            autoFocus
          />
          <DialogFooter className="mt-4">
            <Button type="submit" disabled={actions.busy || !actions.link.trim()}>
              {t("toolbar.list.import")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function SharedLinkDialog({ actions }: { actions: LinkActionsState }) {
  const { t } = useTranslation();
  return (
    <Dialog open={actions.shareOpen} onOpenChange={actions.setShareOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("toolbar.list.sharedTitle")}</DialogTitle>
          <DialogDescription>{t("toolbar.list.sharedHelp")}</DialogDescription>
        </DialogHeader>
        {actions.shared && (
          <div className="space-y-3 text-sm">
            <p className="break-all" data-testid="shared-rentry-url">
              {actions.shared.url}
            </p>
            <p>
              {t("toolbar.list.editCode")} <code>{actions.shared.edit_code}</code>
            </p>
            <Button onClick={() => void navigator.clipboard.writeText(actions.shared?.url ?? "")}>
              {t("toolbar.list.copyUrl")}
            </Button>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
