import { useTranslation } from "react-i18next";

import {
  ContextMenuItem,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
} from "@/components/ui/context-menu";
import { MOD_OPTIONS, optionIds, type ModOption, type SteamCmdItems } from "@/lib/modOptions";
import type { Mod } from "@/lib/types";

/** What the menu needs of the delete and convert options. */
export type ModOptionsMenuActions = {
  /** The Workshop item of each scanned mod that SteamCMD downloaded, by mod id. */
  steamcmdItems: SteamCmdItems;
  /** Whether the game is on Steam, so the Steam and SteamCMD options apply. */
  steam: boolean;
  /** Asks to do an option to these mods (the ones it applies to). */
  onOption: (option: ModOption, ids: string[]) => void;
};

type ModOptionsMenuProps = ModOptionsMenuActions & { mods: Mod[] };

/** A submenu with the delete and convert options that apply to the selected mods. */
export function ModOptionsMenu({ mods, steamcmdItems, steam, onOption }: ModOptionsMenuProps) {
  const { t } = useTranslation();
  const applicable = optionIds(mods, steamcmdItems, steam);
  const shown = MOD_OPTIONS.filter((option) => applicable[option].length > 0);
  if (shown.length === 0) return null;
  return (
    <ContextMenuSub>
      <ContextMenuSubTrigger>{t("mods.menu.options")}</ContextMenuSubTrigger>
      <ContextMenuSubContent>
        {shown.map((option) => (
          <ContextMenuItem key={option} onSelect={() => onOption(option, applicable[option])}>
            {t(`mods.options.${option}.menu`)}
          </ContextMenuItem>
        ))}
      </ContextMenuSubContent>
    </ContextMenuSub>
  );
}
