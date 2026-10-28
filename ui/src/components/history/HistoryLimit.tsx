import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Input } from "@/components/ui/input";

type HistoryLimitProps = { limit: number; onChange: (limit: number) => void };

/** How many saved lists to keep; applied when the field loses focus. */
export function HistoryLimit({ limit, onChange }: HistoryLimitProps) {
  const { t } = useTranslation();
  const [text, setText] = useState(String(limit));

  const commit = () => {
    const next = Number.parseInt(text, 10);
    if (Number.isNaN(next)) setText(String(limit));
    else if (next !== limit) onChange(next);
  };

  return (
    <div className="flex flex-col gap-1 border-t pt-3 text-sm">
      <label className="flex items-center gap-2">
        {t("history.limit.label")}
        <Input
          type="number"
          min={1}
          className="w-24"
          value={text}
          onChange={(event) => setText(event.target.value)}
          onBlur={commit}
          onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
        />
      </label>
      <p className="text-xs text-muted-foreground">{t("history.limit.help")}</p>
    </div>
  );
}
