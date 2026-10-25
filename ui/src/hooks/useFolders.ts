import { useState } from "react";
import { toast } from "sonner";

import { commands, type Folder, type FolderId } from "@/bindings";
import { describeError } from "@/lib/messages";

/** Refresh on every menu opening, so removed folders disappear immediately. */
export function useFolders(gameId: string) {
  const [folders, setFolders] = useState<Folder[]>([]);
  const [isLoading, setLoading] = useState(false);

  const refresh = async () => {
    setLoading(true);
    setFolders([]);
    const result = await commands.listFolders(gameId);
    setLoading(false);
    if (result.status === "error") toast.error(describeError(result.error));
    else setFolders(result.data);
  };

  const openFolder = async (folder: FolderId) => {
    const result = await commands.openFolder(gameId, folder);
    if (result.status === "error") toast.error(describeError(result.error));
  };

  return { folders, isLoading, refresh, openFolder };
}
