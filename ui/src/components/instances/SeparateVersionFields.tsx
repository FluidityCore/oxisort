import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import type { SeparateVersionEditor } from "@/hooks/useSeparateVersion";

export function SeparateVersionFields({ editor }: { editor: SeparateVersionEditor }) {
  const { t } = useTranslation();
  if (!editor.available) return null;
  return (
    <fieldset className="flex flex-col gap-2 rounded-md border p-3">
      <label className="flex items-center gap-2 text-sm font-medium">
        <Checkbox
          disabled={editor.managed}
          checked={editor.enabled}
          onCheckedChange={(on) => editor.setEnabled(on === true)}
        />
        {t("instances.separate.label")}
      </label>
      {editor.enabled && <SeparateFolder editor={editor} />}
      {editor.error && (
        <p role="alert" className="text-sm text-destructive">
          {editor.error}
        </p>
      )}
    </fieldset>
  );
}

function SeparateFolder({ editor }: { editor: SeparateVersionEditor }) {
  const { t } = useTranslation();
  return (
    <>
      <p className="text-sm text-muted-foreground">{t("instances.separate.help")}</p>
      <div className="flex gap-2">
        <Input
          required
          value={editor.gameDir}
          onChange={(e) => editor.setFolder(e.target.value)}
          aria-label={t("instances.separate.folder")}
        />
        <Button type="button" variant="outline" onClick={() => void editor.pick()}>
          {t("instances.separate.browse")}
        </Button>
      </div>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={editor.copyConfig}
          onCheckedChange={(on) => editor.setCopyConfig(on === true)}
        />
        {t("instances.separate.copy")}
      </label>
    </>
  );
}
