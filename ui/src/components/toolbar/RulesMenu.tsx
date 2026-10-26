import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { MenubarContent, MenubarItem, MenubarMenu, MenubarTrigger } from "@/components/ui/menubar";
import { describeRules } from "@/lib/communityRules";
import type { CommunityRules } from "@/lib/types";

type RulesMenuProps = {
  community: CommunityRules | null;
  updating: boolean;
  busy: boolean;
  disabled: boolean;
  onEdit: () => void;
  onUpdate: () => void;
};

/** Your own load-order rules, and the community's, with how fresh those are. */
export function RulesMenu(props: RulesMenuProps) {
  const { t } = useTranslation();
  return (
    <MenubarMenu>
      <MenubarTrigger>{t("toolbar.menu.rules")}</MenubarTrigger>
      <MenubarContent>
        <MenubarItem disabled={props.disabled} onSelect={props.onEdit}>
          {t("toolbar.myRules")}
        </MenubarItem>
        <MenubarItem disabled={props.busy || props.updating} onSelect={props.onUpdate}>
          {props.updating && <LoaderCircle className="animate-spin" />}
          <span className="flex flex-col">
            {t("toolbar.updateRules")}
            <span className="text-xs text-muted-foreground">{describeRules(props.community)}</span>
          </span>
        </MenubarItem>
      </MenubarContent>
    </MenubarMenu>
  );
}
