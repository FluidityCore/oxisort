import { t } from "i18next";
import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { withoutBlacklisted } from "@/hooks/useBlacklistGuard";
import { describeError } from "@/lib/messages";

/** Sent by the Workshop browser window when the user presses its Subscribe button. */
type SubscribeRequest = { game_id: string; item_id: string };

/** Event name of [`SubscribeRequest`], kept in sync with `workshop_browser.rs`. */
const SUBSCRIBE_EVENT = "workshop-subscribe";

/** Items waiting for the user to confirm subscribing to a whole collection. */
export type PendingSubscription = { gameId: string; ids: string[] };

/**
 * Subscribes `target`'s game to Workshop items through Steam, asking first about
 * blacklisted ones, and reports the outcome in toasts. A toast offers `onRescan`
 * when given, since Steam downloads the items in the background. Resolves to
 * the ids Steam subscribed to.
 */
export async function subscribeItems(
  target: string,
  asked: string[],
  onRescan?: () => void,
): Promise<string[]> {
  const ids = await withoutBlacklisted(target, asked);
  if (ids === null) return [];
  const progress = toast.loading(t("workshop.subscribe.progress"));
  const result = await commands.subscribeMods(target, ids);
  toast.dismiss(progress);
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return [];
  }
  const { subscribed, failed } = result.data;
  if (subscribed.length > 0)
    toast.success(
      t("workshop.subscribe.done", { count: subscribed.length }),
      onRescan
        ? { action: { label: t("workshop.subscribe.rescan"), onClick: onRescan } }
        : undefined,
    );
  for (const failure of failed)
    toast.error(
      t("workshop.subscribe.failed", { id: failure.workshop_id, reason: failure.reason }),
    );
  return subscribed;
}

/**
 * Subscribes to what the user picks in the Workshop browser window. A single
 * item is subscribed at once; a collection's items wait in `pending` until
 * `confirm`. After subscribing, a toast offers `onRescan` for the current game.
 */
export function useWorkshopSubscribe(gameId: string, onRescan: () => void) {
  const [pending, setPending] = useState<PendingSubscription | null>(null);

  const subscribe = useCallback(
    async (target: string, asked: string[]) => {
      await subscribeItems(target, asked, target === gameId ? onRescan : undefined);
    },
    [gameId, onRescan],
  );

  const request = useCallback(
    async ({ game_id, item_id }: SubscribeRequest) => {
      const items = await commands.workshopItemIds(item_id);
      if (items.status === "error") {
        toast.error(describeError(items.error));
        return;
      }
      if (items.data.length > 1) setPending({ gameId: game_id, ids: items.data });
      else await subscribe(game_id, items.data);
    },
    [subscribe],
  );

  useEffect(() => {
    const listening = listen<SubscribeRequest>(
      SUBSCRIBE_EVENT,
      (event) => void request(event.payload),
    );
    return () => void listening.then((stop) => stop());
  }, [request]);

  const confirm = async () => {
    const waiting = pending;
    setPending(null);
    if (waiting) await subscribe(waiting.gameId, waiting.ids);
  };

  return { pending, confirm, cancel: () => setPending(null) };
}
