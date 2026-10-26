import { LoaderCircle } from "lucide-react";

import { Button } from "@/components/ui/button";
import { useCatalogUpdate } from "@/hooks/useCatalog";
import { describeCatalog } from "@/lib/catalog";

/** Downloads the Workshop database, which names mods that aren't installed. */
export function DatabasesSection({ gameId }: { gameId: string }) {
  const { status, loaded, updating, update } = useCatalogUpdate(gameId);
  return (
    <section aria-labelledby="settings-databases" className="flex flex-col gap-2">
      <h3 id="settings-databases" className="text-sm font-medium">
        Databases
      </h3>
      <p className="text-sm text-muted-foreground">
        The Workshop database names missing mods and links to their Workshop page. It is
        RimSort&apos;s Steam Workshop Database (CC0), downloaded when you ask.
      </p>
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm" data-testid="catalog-status">
          Workshop database: {loaded ? describeCatalog(status) : "checking…"}
        </p>
        <Button variant="outline" onClick={() => void update()} disabled={!loaded || updating}>
          {updating && <LoaderCircle className="animate-spin" />}
          {status ? "Update Workshop database" : "Download Workshop database"}
        </Button>
      </div>
    </section>
  );
}
