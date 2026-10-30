import { useState } from "react";
import { useTranslation } from "react-i18next";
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

type LinkActionsProps = {
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
};

/** The state of importing a list from a link and of sharing it. */
export function useLinkActions(props: LinkActionsProps) {
  const [importOpen, setImportOpen] = useState(false);
  const [link, setLink] = useState("");
  const [importing, setImporting] = useState(false);
  const sharing = useShareLinkActions(props.onShareRentry);
  const importLink = async () => {
    setImporting(true);
    try {
      if (await props.onImportLink(link)) setImportOpen(false);
    } finally {
      setImporting(false);
    }
  };
  return {
    ...sharing,
    importOpen,
    setImportOpen,
    link,
    setLink,
    importLink,
    busy: importing || sharing.busy,
  };
}

/** Shared feedback for uploading a list from the File menu or an instance. */
export function useShareLinkActions<Args extends unknown[]>(
  onShare: (...args: Args) => Promise<SharedList | null>,
) {
  const [shareOpen, setShareOpen] = useState(false);
  const [shared, setShared] = useState<SharedList | null>(null);
  const [busy, setBusy] = useState(false);
  const share = async (...args: Args) => {
    setBusy(true);
    try {
      const result = await onShare(...args);
      if (result) {
        setShared(result);
        setShareOpen(true);
      }
    } finally {
      setBusy(false);
    }
  };
  return { shareOpen, setShareOpen, shared, busy, share };
}

/** Both dialogs live outside the File menu, which closes on selection. */
export function LinkDialogs({ actions }: { actions: LinkActions }) {
  return (
    <>
      <ImportLinkDialog actions={actions} />
      <SharedLinkDialog actions={actions} />
    </>
  );
}

export type LinkActions = ReturnType<typeof useLinkActions>;

function ImportLinkDialog({ actions }: { actions: LinkActions }) {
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

export function SharedLinkDialog({
  actions,
}: {
  actions: Pick<LinkActions, "shared" | "shareOpen" | "setShareOpen">;
}) {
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
