import { useEffect, useState } from "react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";
import type { ScanResult } from "@/lib/types";

type Sizes = Record<string, number>;

/** Bytes per mod id. `null` until they arrive; fetched again after every scan. */
export function useFolderSizes(gameId: string, scan: ScanResult): Sizes | null {
  // Kept with the scan they were measured for, so old sizes never show for a new scan.
  const [loaded, setLoaded] = useState<{ scan: ScanResult; sizes: Sizes } | null>(null);

  useEffect(() => {
    let current = true;
    void commands.modFolderSizes(gameId).then((result) => {
      if (!current) return;
      if (result.status === "error") toast.error(describeError(result.error));
      else setLoaded({ scan, sizes: result.data });
    });
    return () => {
      current = false;
    };
  }, [gameId, scan]);

  return loaded?.scan === scan ? loaded.sizes : null;
}
