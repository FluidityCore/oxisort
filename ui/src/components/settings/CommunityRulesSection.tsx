import { useTranslation } from "react-i18next";

import type { CommunityRulesSource } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useCommunityRulesSource } from "@/hooks/useCommunityRulesSource";

type Props = {
  gameId: string;
  saved: CommunityRulesSource;
  onSaved: () => void;
};

type SourceFieldsProps = ReturnType<typeof useCommunityRulesSource>;

function SourceFields({ kind, setKind, value, setValue, error, setError }: SourceFieldsProps) {
  const { t } = useTranslation();
  return (
    <>
      <select
        aria-label={t("settings.communityRules.source")}
        className="border-input bg-background text-foreground focus-visible:ring-ring rounded-md border px-3 py-2 text-sm focus-visible:ring-2"
        value={kind}
        onChange={(event) => {
          setKind(event.target.value as CommunityRulesSource["kind"]);
          setError(null);
        }}
      >
        <option value="default">{t("settings.communityRules.default")}</option>
        <option value="url">{t("settings.communityRules.url")}</option>
        <option value="file">{t("settings.communityRules.file")}</option>
      </select>
      {kind !== "default" && (
        <Input
          aria-label={
            kind === "url"
              ? t("settings.communityRules.urlLabel")
              : t("settings.communityRules.fileLabel")
          }
          aria-invalid={error !== null}
          placeholder={
            kind === "url"
              ? t("settings.communityRules.urlPlaceholder")
              : t("settings.communityRules.filePlaceholder")
          }
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
            setError(null);
          }}
        />
      )}
    </>
  );
}

export function CommunityRulesSection({ gameId, saved, onSaved }: Props) {
  const { t } = useTranslation();
  const source = useCommunityRulesSource(gameId, saved, onSaved);
  return (
    <section aria-labelledby="settings-community-rules" className="flex flex-col gap-2">
      <h3 id="settings-community-rules" className="text-sm font-medium">
        {t("settings.communityRules.title")}
      </h3>
      <SourceFields {...source} />
      {source.error && <p className="text-sm text-destructive">{source.error}</p>}
      <div className="flex justify-end">
        <Button onClick={() => void source.save()}>{t("settings.communityRules.save")}</Button>
      </div>
    </section>
  );
}
