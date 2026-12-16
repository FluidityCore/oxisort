import { useEffect, useReducer, useState } from "react";

import { commands, type LogRules } from "@/bindings";
import {
  EMPTY_STATS,
  addStats,
  classify,
  compileRules,
  splitLog,
  type LogLine,
  type LogMatcher,
  type LogStats,
} from "@/lib/logLines";

/** Lines kept while following a log; the oldest go first so memory stays bounded. */
const MAX_LINES = 400_000;

type LogLines = { lines: LogLine[]; stats: LogStats; firstLine: number };

type Action =
  | { type: "load"; text: string; matcher: LogMatcher; firstLine: number }
  | { type: "append"; text: string; matcher: LogMatcher; at: Date };

const EMPTY: LogLines = { lines: [], stats: EMPTY_STATS, firstLine: 1 };
const NO_RULES: LogMatcher = {
  keyConflicts: [],
  modProblems: [],
  knownIssues: [],
  errorLevel: null,
  warningLevel: null,
  modFolders: [],
};
const NO_PATTERNS: LogRules = {
  key_conflicts: [],
  mod_problems: [],
  known_issues: [],
  error_level: null,
  warning_level: null,
};

function reduce(state: LogLines, action: Action): LogLines {
  const arrived = action.type === "append" ? action.at : null;
  const added = splitLog(action.text).map((text) => classify(text, action.matcher, arrived));
  if (action.type === "load")
    return { lines: added, stats: addStats(EMPTY_STATS, added), firstLine: action.firstLine };
  const lines = state.lines.concat(added);
  const stats = addStats(state.stats, added);
  // Dropped lines stay counted: the statistics describe everything the log said.
  const dropped = Math.max(0, lines.length - MAX_LINES);
  return {
    lines: dropped ? lines.slice(dropped) : lines,
    stats,
    firstLine: state.firstLine + dropped,
  };
}

/**
 * The classified lines of the log `text`, and its statistics. Each line is
 * classified once, when it arrives; `append` adds the lines written since
 * without touching the rest. Nothing is shown until the game's `matcher` is known.
 */
export function useLogLines(text: string | null, matcher: LogMatcher | null, firstLine = 1) {
  const [state, dispatch] = useReducer(reduce, EMPTY);
  useEffect(() => {
    dispatch({
      type: "load",
      text: matcher ? (text ?? "") : "",
      matcher: matcher ?? NO_RULES,
      firstLine,
    });
  }, [text, matcher, firstLine]);
  const append = (added: string) => {
    if (matcher) dispatch({ type: "append", text: added, matcher, at: new Date() });
  };
  return { ...state, append };
}

/** The game's own log patterns, compiled; `null` until the backend answered. */
export function useLogMatcher(gameId: string): LogMatcher | null {
  const [matcher, setMatcher] = useState<LogMatcher | null>(null);
  useEffect(() => {
    let current = true;
    void commands.logRules(gameId).then((result) => {
      if (current) setMatcher(compileRules(result.status === "ok" ? result.data : NO_PATTERNS));
    });
    return () => {
      current = false;
    };
  }, [gameId]);
  return matcher;
}
