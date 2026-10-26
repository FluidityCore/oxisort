import { Languages } from "lucide-react";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

/** Marks a mod that has installed translations; the tooltip names them. */
export function TranslationIcon({ names }: { names: string[] | undefined }) {
  if (!names?.length) return null;
  const label = `Translations: ${names.join(", ")}`;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Languages
          className="size-4 shrink-0 text-muted-foreground"
          aria-label={label}
          data-testid="translation-icon"
        />
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
