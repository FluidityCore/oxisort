import { useState } from "react";
import { toast } from "sonner";

import type { CommandError } from "@/bindings";
import { describeError } from "@/lib/messages";

type Saved = { status: "ok" } | { status: "error"; error: CommandError };

/**
 * A setting saved as it is toggled. The checkbox changes at once and goes back
 * (with a toast) if the save fails, so it never lags behind the click.
 */
export function useSavedToggle(initial: boolean, save: (next: boolean) => Promise<Saved>) {
  const [value, setValue] = useState(initial);
  const change = async (next: boolean) => {
    setValue(next);
    const result = await save(next);
    if (result.status === "ok") return;
    setValue(!next);
    toast.error(describeError(result.error));
  };
  return [value, change] as const;
}
