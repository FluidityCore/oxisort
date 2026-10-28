import { t } from "i18next";
import { useState } from "react";
import { toast } from "sonner";

import { commands, type Database, type DatabaseSource } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Edits where one database comes from; `save` checks the URL or file before keeping it. */
export function useDatabaseSource(gameId: string, database: Database, saved: DatabaseSource) {
  const [kind, setKind] = useState<DatabaseSource["kind"]>(saved.kind);
  const [value, setValue] = useState(saved.kind === "default" ? "" : saved.value);
  const [error, setError] = useState<string | null>(null);

  const save = async (name: string) => {
    setError(null);
    const source: DatabaseSource = kind === "default" ? { kind } : { kind, value: value.trim() };
    const result = await commands.setDatabaseSource(gameId, database, source);
    if (result.status === "error") {
      setError(describeError(result.error));
      return;
    }
    toast.success(t("settings.databases.sourceSaved", { name }));
  };

  return { kind, setKind, value, setValue, error, setError, save };
}
