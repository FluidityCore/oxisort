import { t } from "i18next";
import { useCallback, useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import { useUserRulesFiles } from "@/hooks/useUserRulesFiles";
import { setComment } from "@/lib/userRules";
import type { DuplicateRule, IgnoredIssue, RuleComments, RuleSet, UserRules } from "@/lib/types";

const NO_RULES: RuleSet = { relations: {}, tier_members: {} };

export type UserRulesEditor = {
  /** The user's own rules of the game. */
  rules: RuleSet;
  /** A note per rule of `rules`. */
  comments: RuleComments;
  /** The game's tier names, in load order. */
  tiers: string[];
  /** The tiers that force a mod to load early or late, if the game has them. */
  topTier: string | null;
  bottomTier: string | null;
  /** Rules that repeat another rule. */
  duplicates: DuplicateRule[];
  ignored: IgnoredIssue[];
  /** Changes with every saved rule or ignored entry, to validate again. */
  revision: number;
  /** Whether the dialog is open, and which mod it was opened for. */
  open: boolean;
  modId: string | null;
  show: (modId?: string | null) => void;
  setOpen: (open: boolean) => void;
  saveRules: (rules: RuleSet) => Promise<void>;
  /** Sets the note of one rule of a mod; a blank note removes it. */
  saveComment: (modId: string, ruleKey: string, text: string) => Promise<void>;
  /** Resolves once every rule change made so far is saved and applied. */
  saved: () => Promise<void>;
  ignore: (entry: IgnoredIssue) => Promise<void>;
  unignore: (entry: IgnoredIssue) => Promise<void>;
  exportRules: () => Promise<void>;
  importRules: () => Promise<void>;
};

/** The user's rules and ignored issues of a game, saved as soon as they change. */
export function useUserRules(gameId: string): UserRulesEditor {
  const [rules, setRules] = useState<RuleSet>(NO_RULES);
  const [comments, setComments] = useState<RuleComments>({});
  const [tiers, setTiers] = useState<string[]>([]);
  const [topTier, setTopTier] = useState<string | null>(null);
  const [bottomTier, setBottomTier] = useState<string | null>(null);
  const [duplicates, setDuplicates] = useState<DuplicateRule[]>([]);
  const [ignored, setIgnored] = useState<IgnoredIssue[]>([]);
  const [revision, setRevision] = useState(0);
  const [open, setOpen] = useState(false);
  const [modId, setModId] = useState<string | null>(null);
  // Saves run one after the other, so a later one can't be overtaken by an earlier one.
  const pending = useRef<Promise<void>>(Promise.resolve());
  // What the next save builds on, so quick edits don't undo each other.
  const latest = useRef({ rules: NO_RULES, comments: {} as RuleComments });

  const apply = useCallback((user: UserRules) => {
    latest.current = { rules: user.rules, comments: user.comments };
    setRules(user.rules);
    setComments(user.comments);
    setTiers(user.tiers);
    setTopTier(user.top_tier);
    setBottomTier(user.bottom_tier);
    setDuplicates(user.duplicates);
  }, []);

  useEffect(() => {
    void commands.getUserRules(gameId).then((result) => {
      if (result.status === "ok") apply(result.data);
    });
    void commands.listIgnoredIssues(gameId).then((result) => {
      if (result.status === "ok") setIgnored(result.data);
    });
  }, [gameId, apply]);

  const reload = useCallback(async () => {
    const [user, ignoredList] = await Promise.all([
      commands.getUserRules(gameId),
      commands.listIgnoredIssues(gameId),
    ]);
    if (user.status === "ok") apply(user.data);
    if (ignoredList.status === "ok") setIgnored(ignoredList.data);
    setRevision((current) => current + 1);
  }, [gameId, apply]);

  const show = useCallback((id: string | null = null) => {
    setModId(id);
    setOpen(true);
  }, []);

  const commit = useCallback(
    (nextRules: RuleSet, nextComments: RuleComments) => {
      latest.current = { rules: nextRules, comments: nextComments };
      setRules(nextRules);
      setComments(nextComments);
      const save = async () => {
        const result = await commands.saveUserRules(gameId, nextRules, nextComments);
        if (result.status === "error") {
          toast.error(describeError(result.error));
          return;
        }
        const isLatest =
          latest.current.rules === nextRules && latest.current.comments === nextComments;
        if (isLatest) {
          setComments(result.data.comments);
          setDuplicates(result.data.duplicates);
        }
        setRevision((current) => current + 1);
      };
      pending.current = pending.current.then(save);
      return pending.current;
    },
    [gameId],
  );

  const saveRules = useCallback((next: RuleSet) => commit(next, latest.current.comments), [commit]);

  const saveComment = useCallback(
    (id: string, key: string, text: string) =>
      commit(latest.current.rules, setComment(latest.current.comments, id, key, text)),
    [commit],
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

  const files = useUserRulesFiles(gameId, reload);

  return {
    rules,
    comments,
    tiers,
    topTier,
    bottomTier,
    duplicates,
    ignored,
    revision,
    open,
    modId,
    show,
    setOpen,
    saveRules,
    saveComment,
    saved,
    ignore,
    unignore,
    ...files,
  };
}
