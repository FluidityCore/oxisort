import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { SubscribeCollectionDialog } from "@/components/workshop/SubscribeCollectionDialog";
import {
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
  MenubarTrigger,
} from "@/components/ui/menubar";
import { useSteamCmd } from "@/hooks/useSteamCmd";
import { useWorkshopSubscribe } from "@/hooks/useWorkshopSubscribe";
import { describeError } from "@/lib/messages";

type WorkshopMenuProps = {
  gameId: string;
  /** SteamCMD is only for games on Steam. */
  steamCmdSupported: boolean;
  onRescan: () => void;
};

/**
 * Opens the Workshop browser window, and handles the Subscribe requests it
 * sends back (the toolbar is always mounted, so it can listen for them).
 */
export function WorkshopMenu({ gameId, steamCmdSupported, onRescan }: WorkshopMenuProps) {
  const { t } = useTranslation();
  const subscription = useWorkshopSubscribe(gameId, onRescan);
  const open = async () => {
    const result = await commands.openWorkshopBrowser(gameId);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  return (
    <>
      <MenubarMenu>
        <MenubarTrigger>{t("toolbar.menu.workshop")}</MenubarTrigger>
        <MenubarContent>
          <MenubarItem onSelect={() => void open()}>{t("toolbar.browseWorkshop")}</MenubarItem>
          {steamCmdSupported && <SteamCmdMenu />}
        </MenubarContent>
      </MenubarMenu>
      <SubscribeCollectionDialog subscription={subscription} />
    </>
  );
}

/** Installing SteamCMD and clearing its cache, as Settings offers. */
function SteamCmdMenu() {
  const { t } = useTranslation();
  const { info, busy, install, clearCache } = useSteamCmd();
  return (
    <MenubarSub>
      <MenubarSubTrigger>{t("toolbar.steamcmd")}</MenubarSubTrigger>
      <MenubarSubContent>
        <MenubarItem disabled={info === null || busy} onSelect={() => void install()}>
          {info?.installed ? t("settings.steamcmd.reinstall") : t("settings.steamcmd.install")}
        </MenubarItem>
        {info?.installed && (
          <MenubarItem disabled={busy} onSelect={() => void clearCache()}>
            {t("settings.steamcmd.clearCache")}
          </MenubarItem>
        )}
      </MenubarSubContent>
    </MenubarSub>
  );
}
