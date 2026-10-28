import { useTranslation } from "react-i18next";

import { TexturesMenu } from "@/components/toolbar/TexturesMenu";
import {
  MenubarCheckboxItem,
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarTrigger,
} from "@/components/ui/menubar";
import type { ToddsRun } from "@/hooks/useToddsRun";

type ToolsMenuProps = {
  disabled: boolean;
  textures: ToddsRun;
  logOpen: boolean;
  onToggleLog: () => void;
  onTroubleshooting: () => void;
  onFileSearch: () => void;
};

/** Texture optimization, text search in files, the log and the troubleshooting checks. */
export function ToolsMenu(props: ToolsMenuProps) {
  const { t } = useTranslation();
  const { disabled } = props;
  return (
    <MenubarMenu>
      <MenubarTrigger>{t("toolbar.menu.tools")}</MenubarTrigger>
      <MenubarContent>
        <TexturesMenu run={props.textures} disabled={disabled} />
        <MenubarItem disabled={disabled} onSelect={props.onFileSearch}>
          {t("toolbar.fileSearch")}
        </MenubarItem>
        <MenubarCheckboxItem
          checked={props.logOpen}
          disabled={disabled}
          onCheckedChange={props.onToggleLog}
        >
          {t("toolbar.log")}
        </MenubarCheckboxItem>
        <MenubarItem disabled={disabled} onSelect={props.onTroubleshooting}>
          {t("toolbar.troubleshooting")}
        </MenubarItem>
      </MenubarContent>
    </MenubarMenu>
  );
}
