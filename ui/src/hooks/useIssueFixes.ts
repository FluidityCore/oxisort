import { useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { Issue } from "@/lib/types";

/** The game's own issues it can fix (e.g. Bannerlord DLLs Windows blocks), and fixing them. */
export type IssueFixes = {
  /** The code of `issue` when the game can fix it, else `null`. */
  fixable: (issue: Issue) => string | null;
  fix: (issue: Issue, code: string) => void;
};

/** `onFixed` scans again: a fix changes the mod's files. */
export function useIssueFixes(gameId: string, onFixed: () => void): IssueFixes {
  const [codes, setCodes] = useState<string[]>([]);
  useEffect(() => {
    let current = true;
    void commands.gameInfo(gameId).then((result) => {
      if (current && result.status === "ok") setCodes(result.data.fixable_issues);
    });
    return () => {
      current = false;
    };
  }, [gameId]);
  return useMemo(
    () => ({
      fixable: (issue) => {
        const code = typeof issue.kind === "object" ? issue.kind.GameSpecific?.code : undefined;
        return code !== undefined && codes.includes(code) ? code : null;
      },
      fix: (issue, code) => {
        void commands.fixIssue(gameId, issue.mod_id.id, code).then((result) => {
          if (result.status === "error") toast.error(describeError(result.error));
          else onFixed();
        });
      },
    }),
    [gameId, codes, onFixed],
  );
}
