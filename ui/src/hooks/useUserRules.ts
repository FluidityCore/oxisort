import { t } from "i18next";
import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { IgnoredIssue, RuleSet } from "@/lib/types";

const NO_RULES: RuleSet = { relations: {}, tier_members: {} };

export type UserRulesEditor = {
  /** The user's own rules of the game. */
  rules: RuleSet;
  /** The game's tier names, in load order. */
  tiers: string[];
  ignored: IgnoredIssue[];
  /** Changes with every saved rule or ignored entry, to validate again. */
  revision: number;
  /** Whether the dialog is open, and which mod it was opened for. */
  open: boolean;
  modId: string | null;
  show: (modId?: string | null) => void;
  setOpen: (open: boolean) => void;
  saveRules: (rules: RuleSet) => Promise<void>;
  /** Resolves once every rule change made so far is saved and applied. */
  saved: () => Promise<void>;
  ignore: (entry: IgnoredIssue) => Promise<void>;
  unignore: (entry: IgnoredIssue) => Promise<void>;
};

/** The user's rules and ignored issues of a game, saved as soon as they change. */
export function useUserRules(gameId: string): UserRulesEditor {
  const [rules, setRules] = useState<RuleSet>(NO_RULES);
  const [tiers, setTiers] = useState<string[]>([]);
  const [ignored, setIgnored] = useState<IgnoredIssue[]>([]);
  const [revision, setRevision] = useState(0);
  const [open, setOpen] = useState(false);
  const [modId, setModId] = useState<string | null>(null);
  // Saves run one after the other, so a later one can't be overtaken by an earlier one.
  const pending = useRef<Promise<void>>(Promise.resolve());

  useEffect(() => {
    void commands.getUserRules(gameId).then((result) => {
      if (result.status !== "ok") return;
      setRules(result.data.rules);
      setTiers(result.data.tiers);
    });
    void commands.listIgnoredIssues(gameId).then((result) => {
      if (result.status === "ok") setIgnored(result.data);
    });
  }, [gameId]);

  const show = useCallback((id: string | null = null) => {
    setModId(id);
    setOpen(true);
  }, []);

  const saveRules = useCallback(
    (next: RuleSet) => {
      const save = async () => {
        const result = await commands.saveUserRules(gameId, next);
        if (result.status === "error") {
          toast.error(describeError(result.error));
          return;
        }
        setRules(next);
        setRevision((current) => current + 1);
      };
      pending.current = pending.current.then(save);
      return pending.current;
    },
    [gameId],
  );
  const saved = useCallback(() => pending.current, []);

  const change = useCallback(
    async (action: typeof commands.ignoreIssue, entry: IgnoredIssue) => {
      const result = await action(gameId, entry);
      if (result.status === "error") {
        toast.error(describeError(result.error));
        return false;
      }
      setIgnored(result.data);
      setRevision((current) => current + 1);
      return true;
    },
    [gameId],
  );

  const unignore = useCallback(
    async (entry: IgnoredIssue) => void (await change(commands.unignoreIssue, entry)),
    [change],
  );

  const ignore = useCallback(
    async (entry: IgnoredIssue) => {
      if (!(await change(commands.ignoreIssue, entry))) return;
      toast.success(t("rules.ignored.added"), {
        action: { label: t("rules.ignored.undo"), onClick: () => void unignore(entry) },
      });
    },
    [change, unignore],
  );

  return {
    rules,
    tiers,
    ignored,
    revision,
    open,
    modId,
    show,
    setOpen,
    saveRules,
    saved,
    ignore,
    unignore,
  };
}
