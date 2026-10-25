import { useEffect, useState } from "react";

import { commands } from "@/bindings";
import type { Mod } from "@/lib/types";

/** Object URL of the mod's preview image, or `null` if it has none or it can't be read. */
export function useModPreview(gameId: string, mod: Mod | null): string | null {
  const [preview, setPreview] = useState<string | null>(null);
  const modId = mod?.id.id;
  const previewPath = mod?.preview;

  useEffect(() => {
    if (!modId || !previewPath) return;
    let current = true;
    let objectUrl: string | null = null;
    void commands.modPreview(gameId, modId).then((result) => {
      if (!current || result.status === "error") return;
      objectUrl = URL.createObjectURL(new Blob([result.data], { type: "image/png" }));
      setPreview(objectUrl);
    });
    return () => {
      current = false;
      if (objectUrl) URL.revokeObjectURL(objectUrl);
      setPreview(null);
    };
  }, [gameId, modId, previewPath]);

  return preview;
}
