import { Languages } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

/** Marks a mod that has installed translations; the tooltip names them. */
export function TranslationIcon({ names }: { names: string[] | undefined }) {
  const { t } = useTranslation();
  if (!names?.length) return null;
  const label = t("mods.translations.installed", { names: names.join(", ") });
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
