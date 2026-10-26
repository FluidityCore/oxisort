import { Images } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { ToddsRun } from "@/hooks/useToddsRun";

/** Optimizes or deletes the textures of every active mod. Hidden for games that can't. */
export function TexturesButton({ run, disabled }: { run: ToddsRun; disabled: boolean }) {
  if (!run.supported) return null;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="sm" disabled={disabled}>
          <Images /> Textures
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem onSelect={run.optimizeActive}>Optimize active mods</DropdownMenuItem>
        <DropdownMenuItem onSelect={run.cleanActive}>
          Delete optimized textures of active mods…
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
