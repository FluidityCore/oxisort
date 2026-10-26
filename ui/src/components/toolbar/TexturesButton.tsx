import { Images } from "lucide-react";
import { useTranslation } from "react-i18next";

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
  const { t } = useTranslation();
  if (!run.supported) return null;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="sm" disabled={disabled}>
          <Images /> {t("toolbar.textures.label")}
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem onSelect={run.optimizeActive}>
          {t("toolbar.textures.optimize")}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={run.cleanActive}>
          {t("toolbar.textures.clean")}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
