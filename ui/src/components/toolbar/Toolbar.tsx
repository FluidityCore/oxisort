import { ArrowDownUp, RefreshCw, Save } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { ScanResult } from "@/lib/types";

type ToolbarProps = {
  scan: ScanResult | null;
  busy: boolean;
  onRescan: () => void;
  onSort: () => void;
};

export function Toolbar({ scan, busy, onRescan, onSort }: ToolbarProps) {
  return (
    <header className="flex items-center gap-3 border-b px-3 py-2">
      <h1 className="font-semibold">Oxisort</h1>
      {scan && (
        <p className="min-w-0 truncate text-xs text-muted-foreground">
          {scan.game_version ? `v${scan.game_version} · ` : ""}
          {scan.paths.game_dir}
        </p>
      )}
      <div className="ml-auto flex gap-2">
        <Button variant="outline" size="sm" onClick={onRescan} disabled={busy}>
          <RefreshCw /> Rescan
        </Button>
        <Button size="sm" onClick={onSort} disabled={busy || !scan}>
          <ArrowDownUp /> Sort
        </Button>
        <Tooltip>
          <TooltipTrigger asChild>
            {/* Disabled buttons don't fire pointer events, so the span hosts the tooltip. */}
            <span tabIndex={0}>
              <Button variant="outline" size="sm" disabled>
                <Save /> Save
              </Button>
            </span>
          </TooltipTrigger>
          <TooltipContent>
            Saving needs the game's active mod list, which isn't supported yet.
          </TooltipContent>
        </Tooltip>
      </div>
    </header>
  );
}
