import { useLibraryImage } from "@/hooks/useLibraryImage";

/**
 * The open game's artwork, blurred and faint, over the whole app. It never takes clicks, sits
 * under dialogs and menus, and only shows while the appearance turns it on (index.css).
 */
export function GameBackdrop({ gameId }: { gameId: string }) {
  const hero = useLibraryImage(gameId, "hero").data;
  if (!hero) return null;
  return (
    <div
      aria-hidden="true"
      data-testid="game-backdrop"
      className="game-backdrop pointer-events-none fixed inset-0 z-40 bg-cover bg-center blur-sm"
      style={{ backgroundImage: `url(${hero})` }}
    />
  );
}
