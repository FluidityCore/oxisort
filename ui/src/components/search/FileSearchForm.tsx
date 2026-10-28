import type { TFunction } from "i18next";
import { Search, Square } from "lucide-react";
import type { FormEvent } from "react";
import { useTranslation } from "react-i18next";

import type { FileSearchInfo } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import type { FileSearch, ScopeChoice, SearchForm } from "@/hooks/useFileSearch";

type FileSearchFormProps = { search: FileSearch };

type Toggle = { key: keyof SearchForm; label: string; shown: boolean };

const SCOPES: ScopeChoice[] = ["all", "active", "inactive", "config"];

/** The text to look for, where, and which files to leave out. */
export function FileSearchForm({ search }: FileSearchFormProps) {
  const { t } = useTranslation();
  const { form, info, searching } = search;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (!searching && form.query !== "") search.start();
  };
  return (
    <form className="flex flex-col gap-3" onSubmit={submit}>
      <div className="flex gap-2">
        <Input
          autoFocus
          value={form.query}
          placeholder={t("fileSearch.placeholder")}
          aria-label={t("fileSearch.query")}
          onChange={(event) => search.update({ query: event.target.value })}
        />
        {searching ? (
          <Button type="button" variant="outline" onClick={search.cancel}>
            <Square /> {t("fileSearch.stop")}
          </Button>
        ) : (
          <Button type="submit" disabled={form.query === ""}>
            <Search /> {t("fileSearch.search")}
          </Button>
        )}
      </div>
      <ScopePicker search={search} />
      <OptionToggles search={search} info={info} />
    </form>
  );
}

function ScopePicker({ search }: FileSearchFormProps) {
  const { t } = useTranslation();
  const { form, info } = search;
  return (
    <div
      role="radiogroup"
      aria-label={t("fileSearch.scope.label")}
      className="flex flex-wrap gap-4"
    >
      {SCOPES.map((scope) => (
        <label key={scope} className="flex items-center gap-1.5">
          <input
            type="radio"
            name="file-search-scope"
            checked={form.scope === scope}
            disabled={scope === "config" && !info?.config_folder}
            onChange={() => search.update({ scope })}
          />
          {t(`fileSearch.scope.${scope}`)}
        </label>
      ))}
    </div>
  );
}

function toggles(info: FileSearchInfo | null, t: TFunction): Toggle[] {
  return [
    { key: "case_sensitive", label: t("fileSearch.options.caseSensitive"), shown: true },
    { key: "regex", label: t("fileSearch.options.regex"), shown: true },
    {
      key: "data_files_only",
      label: t("fileSearch.options.dataOnly", { extension: info?.data_extension ?? "" }),
      shown: info?.data_extension != null,
    },
    {
      key: "skip_translations",
      label: t("fileSearch.options.skipTranslations"),
      shown: info?.translations === true,
    },
    { key: "skip_git", label: t("fileSearch.options.skipGit"), shown: true },
    { key: "skip_source", label: t("fileSearch.options.skipSource"), shown: info?.source === true },
    {
      key: "skip_textures",
      label: t("fileSearch.options.skipTextures"),
      shown: info?.textures === true,
    },
  ];
}

function OptionToggles({ search, info }: FileSearchFormProps & { info: FileSearchInfo | null }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap gap-x-4 gap-y-2">
      {toggles(info, t)
        .filter((toggle) => toggle.shown)
        .map((toggle) => (
          <label key={toggle.key} className="flex items-center gap-1.5">
            <Checkbox
              checked={search.form[toggle.key] === true}
              onCheckedChange={(next) => search.update({ [toggle.key]: next === true })}
            />
            {toggle.label}
          </label>
        ))}
    </div>
  );
}
