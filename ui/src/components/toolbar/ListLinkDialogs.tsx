import { useId, useState } from "react";
import { Check, CircleCheck, Copy, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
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
  const { shared } = actions;
  return (
    <Dialog open={actions.shareOpen} onOpenChange={actions.setShareOpen}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <CircleCheck className="size-5 text-primary" aria-hidden="true" />
            {t("toolbar.list.sharedTitle")}
          </DialogTitle>
          <DialogDescription>{t("toolbar.list.sharedHelp")}</DialogDescription>
        </DialogHeader>
        {shared && <SharedListFields shared={shared} />}
        <DialogFooter>
          {shared && (
            <CopyButton
              variant="outline"
              text={`${shared.url}\n${t("toolbar.list.editCodeLabel")}: ${shared.edit_code}`}
              label={t("toolbar.list.copyBoth")}
            />
          )}
          <Button onClick={() => actions.setShareOpen(false)}>{t("toolbar.list.done")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function SharedListFields({ shared }: { shared: SharedList }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-4 text-sm">
      <CopyField
        label={t("toolbar.list.urlLabel")}
        value={shared.url}
        copyLabel={t("toolbar.list.copyUrl")}
        testId="shared-rentry-url"
      />
      <CopyField
        label={t("toolbar.list.editCodeLabel")}
        value={shared.edit_code}
        copyLabel={t("toolbar.list.copyCode")}
      />
      <p className="flex gap-2 rounded-md border border-warning/40 bg-warning/10 p-3 text-xs">
        <TriangleAlert className="size-4 shrink-0 text-warning" aria-hidden="true" />
        {t("toolbar.list.editCodeWarning")}
      </p>
    </div>
  );
}

type CopyFieldProps = { label: string; value: string; copyLabel: string; testId?: string };

/** A read-only value that selects itself on focus, with a button that copies it. */
function CopyField({ label, value, copyLabel, testId }: CopyFieldProps) {
  const id = useId();
  return (
    <div className="space-y-1.5">
      <label htmlFor={id} className="text-xs font-medium text-muted-foreground">
        {label}
      </label>
      <div className="flex gap-2">
        <Input
          id={id}
          readOnly
          value={value}
          data-testid={testId}
          className="font-mono"
          onFocus={(event) => event.currentTarget.select()}
        />
        <CopyButton variant="outline" text={value} label={copyLabel} iconOnly />
      </div>
    </div>
  );
}

type CopyButtonProps = {
  text: string;
  label: string;
  variant: "outline" | "default";
  iconOnly?: boolean;
};

/** Copies `text`, and shows a check for a moment once it's on the clipboard. */
function CopyButton({ text, label, variant, iconOnly = false }: CopyButtonProps) {
  const { t } = useTranslation();
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      toast.error(t("app.clipboard.failed"));
    }
  };
  const Icon = copied ? Check : Copy;
  return (
    <Button
      variant={variant}
      size={iconOnly ? "icon" : "default"}
      aria-label={iconOnly ? label : undefined}
      title={iconOnly ? label : undefined}
      onClick={() => void copy()}
    >
      <Icon className={copied ? "text-primary" : undefined} />
      {!iconOnly && (copied ? t("toolbar.list.copied") : label)}
    </Button>
  );
}
