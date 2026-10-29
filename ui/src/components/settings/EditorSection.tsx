import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useEditorSettings } from "@/hooks/useExternalEditor";

/** App-wide text editor that opens mod folders and logs; empty means none is set up. */
export function EditorSection() {
  const { t } = useTranslation();
  const { path, setPath, args, setArgs, ready, pick, save } = useEditorSettings();
  return (
    <section aria-labelledby="settings-editor" className="flex flex-col gap-2">
      <h3 id="settings-editor" className="text-sm font-medium">
        {t("editor.title")}
      </h3>
      <p className="text-sm text-muted-foreground">{t("editor.description")}</p>
      <div className="flex gap-2">
        <Input
          value={path}
          onChange={(event) => setPath(event.target.value)}
          placeholder={t("editor.pathPlaceholder")}
          aria-label={t("editor.path")}
          disabled={!ready}
        />
        <Button variant="outline" onClick={() => void pick()} disabled={!ready}>
          {t("editor.pick")}
        </Button>
      </div>
      <Input
        value={args}
        onChange={(event) => setArgs(event.target.value)}
        placeholder="--reuse-window %path%"
        aria-label={t("editor.args")}
        disabled={!ready}
      />
      <p className="text-xs text-muted-foreground">{t("editor.argsHelp")}</p>
      <div className="flex flex-wrap justify-end gap-2">
        <Button variant="outline" onClick={() => void save(null)} disabled={!ready}>
          {t("editor.clear")}
        </Button>
        <Button onClick={() => void save(path.trim() || null)} disabled={!ready}>
          {t("editor.save")}
        </Button>
      </div>
    </section>
  );
}
