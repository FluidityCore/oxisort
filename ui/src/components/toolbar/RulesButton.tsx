import { BookDown, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { describeRules } from "@/lib/communityRules";
import type { CommunityRules } from "@/lib/types";

type RulesButtonProps = {
  community: CommunityRules | null;
  updating: boolean;
  disabled: boolean;
  onUpdate: () => void;
};

/** Downloads the community load-order rules; the tooltip says how fresh they are. */
export function RulesButton({ community, updating, disabled, onUpdate }: RulesButtonProps) {
  const { t } = useTranslation();
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button variant="outline" size="sm" onClick={onUpdate} disabled={disabled || updating}>
          {updating ? <LoaderCircle className="animate-spin" /> : <BookDown />}{" "}
          {t("toolbar.updateRules")}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{describeRules(community)}</TooltipContent>
    </Tooltip>
  );
}
