import { t } from "i18next";
import { useEffect, useEffectEvent } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import type { GameLaunch } from "@/hooks/useLaunch";
import { countLogErrors, updatedAfterLaunch } from "@/lib/logExit";
import { compileRules } from "@/lib/logLines";

/** Steam may replace its child process: check the executable on returning to Oxisort. */
export function useLaunchLogNotice(
  gameId: string,
  launch: GameLaunch | null,
  onOpen: (name: string) => void,
) {
  const openLog = useEffectEvent(onOpen);
  useEffect(() => {
    if (!launch || launch.gameId !== gameId) return;
    let active = true;
    let checking = false;
    let handled = false;
    const check = async () => {
      if (!active || checking || handled || document.visibilityState === "hidden") return;
      checking = true;
      try {
        const result = await logAfterExit(gameId, launch.at);
        if (!active || !result) return;
        handled = true;
        if (result.errors) showExitNotice(gameId, launch.at, result, () => openLog(result.name));
      } finally {
        checking = false;
      }
    };
    const stop = watchWindowReturn(check, launch.at);
    return () => {
      active = false;
      stop();
    };
  }, [gameId, launch]);
}

function watchWindowReturn(check: () => Promise<void>, launchedAt: number) {
  let timer: ReturnType<typeof setTimeout>;
  const onFocus = () => {
    clearTimeout(timer);
    timer = setTimeout(() => void check(), Math.max(0, launchedAt + 2000 - Date.now()));
  };
  window.addEventListener("focus", onFocus);
  document.addEventListener("visibilitychange", onFocus);
  return () => {
    clearTimeout(timer);
    window.removeEventListener("focus", onFocus);
    document.removeEventListener("visibilitychange", onFocus);
  };
}

function showExitNotice(
  gameId: string,
  at: number,
  result: { name: string; errors: number },
  onOpen: () => void,
) {
  toast.error(t("log.closedErrors", { total: result.errors }), {
    id: `game-log:${gameId}:${at}`,
    duration: Infinity,
    action: { label: t("log.viewLog"), onClick: onOpen },
  });
}

async function logAfterExit(gameId: string, at: number) {
  const running = await commands.isGameRunning(gameId);
  if (running.status !== "ok" || running.data) return null;
  const listed = await commands.listLogs(gameId);
  if (listed.status !== "ok") return null;
  const latest = listed.data[0];
  if (!latest || !updatedAfterLaunch(latest, at)) return { name: "", errors: 0 };
  const [content, rules] = await Promise.all([
    commands.readLog(gameId, latest.name),
    commands.logRules(gameId),
  ]);
  if (content.status !== "ok") return null;
  const matcher = rules.status === "ok" ? compileRules(rules.data) : undefined;
  return { name: latest.name, errors: countLogErrors(content.data.text, matcher) };
}
