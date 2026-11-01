import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Shared by the recent-update badge and the log's suspects. */
export function useOpenWorkshopChangelog(gameId: string) {
  return (id: string) => {
    void commands.openWorkshopChangelog(gameId, id).then((result) => {
      if (result.status === "error") toast.error(describeError(result.error));
    });
  };
}

/** Opens the installed mod's page without requiring a downloaded catalog. */
export function useOpenModUrl(gameId: string) {
  return (id: string) => {
    void commands.openModUrl(gameId, id).then((result) => {
      if (result.status === "error") toast.error(describeError(result.error));
    });
  };
}

/** Opens a link from a description in the system browser; the backend allows only http(s). */
export function useOpenWebUrl() {
  return (url: string) => {
    void commands.openWebUrl(url).then((result) => {
      if (result.status === "error") toast.error(describeError(result.error));
    });
  };
}
