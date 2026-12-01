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
import { Checkbox } from "@/components/ui/checkbox";

type LinkActionsProps = {
  onImportLink: (link: string) => Promise<boolean>;
  onShareRentry: () => Promise<SharedList | null>;
  onShareAnnotated: (
    includeComments: boolean,
    includePatches: boolean,
  ) => Promise<SharedList | null>;
};

/** The state of importing a list from a link and of sharing it. */
export function useLinkActions(props: LinkActionsProps) {
  const [importOpen, setImportOpen] = useState(false);
  const [link, setLink] = useState("");
  const [importing, setImporting] = useState(false);
  const sharing = useShareLinkActions(props.onShareRentry, props.onShareAnnotated);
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
  onTaggedShare: (
    includeComments: boolean,
    includePatches: boolean,
    ...args: Args
  ) => Promise<SharedList | null>,
) {
  const [shareOpen, setShareOpen] = useState(false);
  const [shared, setShared] = useState<SharedList | null>(null);
  const [busy, setBusy] = useState(false);
  const publish = async (action: () => Promise<SharedList | null>) => {
    setBusy(true);
    try {
      const result = await action();
      if (result) {
        setShared(result);
        setShareOpen(true);
      }
    } finally {
      setBusy(false);
    }
  };
  const share = (...args: Args) => publish(() => onShare(...args));
  const tagged = useTaggedShare((comments, patches, ...args: Args) =>
    publish(() => onTaggedShare(comments, patches, ...args)),
  );
  return { shareOpen, setShareOpen, shared, busy, share, ...tagged };
}

function useTaggedShare<Args extends unknown[]>(
  publish: (comments: boolean, patches: boolean, ...args: Args) => Promise<void>,
) {
  const [pending, setPending] = useState<Args | null>(null);
  const [includeComments, setIncludeComments] = useState(false);
  const [includePatches, setIncludePatches] = useState(false);
  const prepareShare = (...args: Args) => {
    setIncludeComments(false);
    setIncludePatches(false);
    setPending(args);
  };
  const confirm = async () => {
    if (!pending) return;
    await publish(includeComments, includePatches, ...pending);
    setPending(null);
  };
  const tagged = {
    open: pending !== null,
    close: () => setPending(null),
    includeComments,
    setIncludeComments,
    includePatches,
    setIncludePatches,
    confirm,
  };
  return { prepareShare, tagged };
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
type ShareActions = Pick<LinkActions, "shared" | "shareOpen" | "setShareOpen" | "tagged" | "busy">;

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

export function SharedLinkDialog({ actions }: { actions: ShareActions }) {
  const { t } = useTranslation();
  const { shared } = actions;
  return (
    <>
      <ShareOptionsDialog actions={actions.tagged} busy={actions.busy} />
      <Dialog open={actions.shareOpen} onOpenChange={actions.setShareOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <CircleCheck className="size-5 text-primary" aria-hidden="true" />
              {t(shared?.edit_code ? "toolbar.list.sharedTitle" : "toolbar.list.privateTitle")}
            </DialogTitle>
            <DialogDescription>
              {t(shared?.edit_code ? "toolbar.list.sharedHelp" : "toolbar.list.privateHelp")}
            </DialogDescription>
          </DialogHeader>
          {shared && <SharedListFields shared={shared} />}
          <ShareFooter actions={actions} />
        </DialogContent>
      </Dialog>
    </>
  );
}

function ShareFooter({ actions }: { actions: ShareActions }) {
  const { t } = useTranslation();
  const { shared } = actions;
  return (
    <DialogFooter>
      {shared?.edit_code && (
        <CopyButton
          variant="outline"
          text={`${shared.url}\n${t("toolbar.list.editCodeLabel")}: ${shared.edit_code}`}
          label={t("toolbar.list.copyBoth")}
        />
      )}
      <Button onClick={() => actions.setShareOpen(false)}>{t("toolbar.list.done")}</Button>
    </DialogFooter>
  );
}

function ShareOptionsDialog({ actions, busy }: { actions: LinkActions["tagged"]; busy: boolean }) {
  const { t } = useTranslation();
  return (
    <Dialog open={actions.open} onOpenChange={(open) => !open && !busy && actions.close()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("toolbar.list.shareTagged")}</DialogTitle>
          <DialogDescription>{t("toolbar.list.privateHelp")}</DialogDescription>
        </DialogHeader>
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            checked={actions.includeComments}
            disabled={busy}
            onCheckedChange={(checked) => actions.setIncludeComments(checked === true)}
          />
          {t("toolbar.list.includeComments")}
        </label>
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            checked={actions.includePatches}
            disabled={busy}
            onCheckedChange={(checked) => actions.setIncludePatches(checked === true)}
          />
          {t("toolbar.list.includePatches")}
        </label>
        <DialogFooter>
          <Button disabled={busy} onClick={() => void actions.confirm()}>
            {t("toolbar.list.shareTagged")}
          </Button>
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
      {shared.edit_code && (
        <>
          <CopyField
            label={t("toolbar.list.editCodeLabel")}
            value={shared.edit_code}
            copyLabel={t("toolbar.list.copyCode")}
          />
          <p className="flex gap-2 rounded-md border border-warning/40 bg-warning/10 p-3 text-xs">
            <TriangleAlert className="size-4 shrink-0 text-warning" aria-hidden="true" />
            {t("toolbar.list.editCodeWarning")}
          </p>
        </>
      )}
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
