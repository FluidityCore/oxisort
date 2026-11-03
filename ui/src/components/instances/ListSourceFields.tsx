import { useTranslation } from "react-i18next";

import { Input } from "@/components/ui/input";
import { isTyped, LIST_KINDS, type ListKind } from "@/lib/instanceSeed";

export type ListSource = { kind: ListKind; text: string };

type ListSourceFieldsProps = {
  value: ListSource;
  onChange: (value: ListSource) => void;
};

/** Where the list of a new instance comes from: a link, a collection, a file or a saved game. */
export function ListSourceFields({ value, onChange }: ListSourceFieldsProps) {
  const { t } = useTranslation();
  return (
    <fieldset className="flex flex-col gap-1.5 rounded-md border p-3 text-sm">
      <legend className="px-1 font-medium">{t("instances.fromList.source")}</legend>
      {LIST_KINDS.map((kind) => (
        <label key={kind} className="flex items-center gap-2">
          <input
            type="radio"
            name="instance-list-source"
            className="accent-primary"
            checked={value.kind === kind}
            onChange={() => onChange({ ...value, kind })}
          />
          {t(`instances.fromList.${kind}`)}
        </label>
      ))}
      {isTyped(value.kind) ? (
        <Input
          required
          value={value.text}
          onChange={(event) => onChange({ ...value, text: event.target.value })}
          aria-label={t(`instances.fromList.${value.kind}Label`)}
          placeholder={t(`instances.fromList.${value.kind}Placeholder`)}
        />
      ) : (
        <p className="text-muted-foreground">{t("instances.fromList.pickHelp")}</p>
      )}
    </fieldset>
  );
}
