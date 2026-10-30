import { useEffect, useState } from "react";
import { commands } from "@/bindings";
import { describeError } from "@/lib/messages";

type ImageResult = { key: string; data: string | null; error: string | null };

/** Owns the image URL and releases its bytes when the card changes or unmounts. */
export function useLibraryImage(
  gameId: string,
  kind: "hero" | "logo" | "cover",
  revision = 0,
  enabled = true,
) {
  const key = JSON.stringify([gameId, kind, revision]);
  const [result, setResult] = useState<ImageResult | null>(null);
  useEffect(() => {
    if (!enabled) return;
    let current = true;
    let url: string | null = null;
    const request =
      kind === "cover" ? commands.instanceCover(gameId) : commands.gameArt(gameId, kind);
    void request.then((response) => {
      if (!current) return;
      if (response.status === "error") {
        return setResult({ key, data: null, error: describeError(response.error) });
      }
      url = URL.createObjectURL(new Blob([response.data]));
      setResult({ key, data: url, error: null });
    });
    return () => {
      current = false;
      if (url) URL.revokeObjectURL(url);
    };
  }, [gameId, kind, key, enabled]);
  const current = enabled && result?.key === key ? result : null;
  return {
    data: current?.data ?? null,
    error: current?.error ?? null,
    isLoading: enabled && !current,
  };
}
