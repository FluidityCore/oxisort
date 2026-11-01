import { useTranslation } from "react-i18next";

import { ConfirmAction } from "@/components/settings/ConfirmAction";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useEditorSettings } from "@/hooks/useExternalEditor";

/** App-wide text editor that opens mod folders and logs; empty means none is set up. Saved as it is edited. */
export function EditorSection() {
  const { t } = useTranslation();
  const { path, setPath, args, setArgs, ready, pick, save } = useEditorSettings();
  return (
    <section
      aria-labelledby="settings-editor"
      className="flex flex-col gap-2 @3xl:col-span-2 [&>*]:max-w-2xl"
    >
      <h3 id="settings-editor" className="text-sm font-medium">
        {t("editor.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("editor.description")}</p>
      <label className="flex flex-col gap-1.5 text-sm">
        {t("editor.path")}
        <span className="flex gap-2">
          <Input
            value={path}
            onChange={(event) => setPath(event.target.value)}
            onBlur={() => void save()}
            placeholder={t("editor.pathPlaceholder")}
            disabled={!ready}
          />
          <Button variant="outline" onClick={() => void pick()} disabled={!ready}>
            {t("editor.pick")}
          </Button>
        </span>
      </label>
      <label className="flex flex-col gap-1.5 text-sm">
        {t("editor.args")}
        <Input
          value={args}
          onChange={(event) => setArgs(event.target.value)}
          onBlur={() => void save()}
          placeholder="--reuse-window %path%"
          disabled={!ready}
        />
      </label>
      <p className="text-sm text-muted-foreground">{t("editor.argsHelp")}</p>
      <div className="flex justify-end">
        <ConfirmAction
          label={t("editor.clear")}
          title={t("editor.clearConfirmTitle")}
          body={t("editor.clearConfirmBody")}
          disabled={!ready || !path}
          onConfirm={() => void save(null)}
        />
      </div>
    </section>
  );
}
