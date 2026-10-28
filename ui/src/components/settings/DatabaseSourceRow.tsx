import { useTranslation } from "react-i18next";

import type { Database, DatabaseSource } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useDatabaseSource } from "@/hooks/useDatabaseSource";

type Props = {
  gameId: string;
  database: Database;
  saved: DatabaseSource;
};

type SourceFieldsProps = ReturnType<typeof useDatabaseSource> & { name: string };

function SourceFields({
  name,
  kind,
  setKind,
  value,
  setValue,
  error,
  setError,
}: SourceFieldsProps) {
  const { t } = useTranslation();
  const isUrl = kind === "url";
  return (
    <>
      <select
        aria-label={t("settings.databases.source", { name })}
        className="border-input bg-background text-foreground focus-visible:ring-ring rounded-md border px-3 py-2 text-sm focus-visible:ring-2"
        value={kind}
        onChange={(event) => {
          setKind(event.target.value as DatabaseSource["kind"]);
          setError(null);
        }}
      >
        <option value="default">{t("settings.databases.default")}</option>
        <option value="url">{t("settings.databases.url")}</option>
        <option value="file">{t("settings.databases.file")}</option>
      </select>
      {kind !== "default" && (
        <Input
          aria-label={t(isUrl ? "settings.databases.urlLabel" : "settings.databases.fileLabel", {
            name,
          })}
          aria-invalid={error !== null}
          placeholder={t(
            isUrl ? "settings.databases.urlPlaceholder" : "settings.databases.filePlaceholder",
          )}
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

/** Where one database comes from: the game's own source, a URL or a local file. */
export function DatabaseSourceRow({ gameId, database, saved }: Props) {
  const { t } = useTranslation();
  const name = t(`settings.databases.names.${database}`);
  const source = useDatabaseSource(gameId, database, saved);
  return (
    <div role="group" aria-label={name} className="flex flex-col gap-2">
      <h4 className="text-sm font-medium">{name}</h4>
      <SourceFields name={name} {...source} />
      {source.error && <p className="text-sm text-destructive">{source.error}</p>}
      <div className="flex justify-end">
        <Button
          variant="outline"
          aria-label={t("settings.databases.save", { name })}
          onClick={() => void source.save(name)}
        >
          {t("settings.databases.saveShort")}
        </Button>
      </div>
    </div>
  );
}
