import { Gamepad2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import type { Instance } from "@/bindings";
import { SeparateVersionFields } from "@/components/instances/SeparateVersionFields";
import { useSeparateVersion } from "@/hooks/useSeparateVersion";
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
import type { InstancesApi } from "@/hooks/useInstances";
import { useLibraryImage } from "@/hooks/useLibraryImage";

type EditProps = { instance: Instance; instances: InstancesApi; onClose: () => void };

function useInstanceEdit({ instance, instances, onClose }: EditProps) {
  const [name, setName] = useState(instance.name);
  const [saving, setSaving] = useState(false);
  const version = useSeparateVersion(instance.key, true);
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    const unchanged = instance.is_default || name.trim() === instance.name;
    const linked =
      !version.needsLink ||
      (await instances.actions.separate(instance.key, version.gameDir.trim(), version.copyConfig));
    if (linked && (unchanged || (await instances.actions.rename(name, instance.key)))) onClose();
    setSaving(false);
  };
  return { name, setName, saving, version, submit };
}

export function EditInstanceDialog({ instance, instances, onClose }: EditProps) {
  const { t } = useTranslation();
  const { name, setName, saving, version, submit } = useInstanceEdit({
    instance,
    instances,
    onClose,
  });
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent>
        <form className="flex flex-col gap-3" onSubmit={(event) => void submit(event)}>
          <DialogHeader>
            <DialogTitle>{t("instances.edit.title")}</DialogTitle>
            <DialogDescription>{t("instances.edit.description")}</DialogDescription>
          </DialogHeader>
          <EditName
            instance={instance}
            name={name}
            onName={setName}
            saving={saving}
            error={instances.error}
          />
          <InstanceCoverEditor instance={instance} instances={instances} />
          <SeparateVersionFields editor={version} />
          {instances.error && (
            <p role="alert" className="text-sm text-destructive">
              {instances.error}
            </p>
          )}
          <EditFooter saving={saving} onClose={onClose} />
        </form>
      </DialogContent>
    </Dialog>
  );
}

function InstanceCoverEditor({ instance, instances }: Omit<EditProps, "onClose">) {
  const { t } = useTranslation();
  const cover = useLibraryImage(instance.key, "cover", instances.version);
  const [busy, setBusy] = useState(false);
  const change = async (remove: boolean) => {
    setBusy(true);
    try {
      await (remove
        ? instances.actions.clearCover(instance.key)
        : instances.actions.setCover(instance.key));
    } finally {
      setBusy(false);
    }
  };
  return (
    <fieldset className="space-y-3" disabled={busy}>
      <legend className="text-sm font-medium">{t("instances.cover.label")}</legend>
      <CoverPreview src={cover.data} />
      <div className="flex gap-2">
        <Button type="button" variant="outline" onClick={() => void change(false)}>
          {t("instances.cover.change")}
        </Button>
        <Button
          type="button"
          variant="outline"
          disabled={!cover.data}
          onClick={() => void change(true)}
        >
          {t("instances.cover.remove")}
        </Button>
      </div>
    </fieldset>
  );
}

function EditName({
  instance,
  name,
  onName,
  saving,
  error,
}: {
  instance: Instance;
  name: string;
  onName: (value: string) => void;
  saving: boolean;
  error: string | null;
}) {
  const { t } = useTranslation();
  return (
    <Input
      autoFocus
      value={instance.is_default ? t("instances.default") : name}
      disabled={instance.is_default || saving}
      onChange={(event) => onName(event.target.value)}
      aria-label={t("instances.name")}
      aria-invalid={error !== null}
    />
  );
}

function EditFooter({ saving, onClose }: { saving: boolean; onClose: () => void }) {
  const { t } = useTranslation();
  return (
    <DialogFooter>
      <Button type="button" variant="outline" onClick={onClose}>
        {t("common.cancel")}
      </Button>
      <Button type="submit" disabled={saving}>
        {t("common.save")}
      </Button>
    </DialogFooter>
  );
}

function CoverPreview({ src }: { src: string | null }) {
  const { t } = useTranslation();
  return (
    <div className="flex h-36 items-center justify-center overflow-hidden rounded-md bg-muted">
      {src ? (
        <img src={src} alt={t("instances.cover.preview")} className="size-full object-cover" />
      ) : (
        <Gamepad2 className="size-10 text-muted-foreground" aria-hidden="true" />
      )}
    </div>
  );
}
