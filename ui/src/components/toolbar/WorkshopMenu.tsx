import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { AcfDialog } from "@/components/workshop/AcfDialog";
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
import { toolbarLabels } from "@/lib/toolbarLabels";
import type { ScanResult } from "@/lib/types";

type WorkshopMenuProps = {
  gameId: string;
  /** SteamCMD is only for games on Steam. */
  steamCmdSupported: boolean;
  downloadList: { count: number; onOpen: () => void };
  scan: ScanResult | null;
  onRescan: () => void;
};

/**
 * Opens the Workshop browser window, and handles the Subscribe requests it
 * sends back (the toolbar is always mounted, so it can listen for them).
 */
export function WorkshopMenu({
  gameId,
  steamCmdSupported,
  downloadList,
  scan,
  onRescan,
}: WorkshopMenuProps) {
  const { t } = useTranslation();
  const [acfOpen, setAcfOpen] = useState(false);
  const subscription = useWorkshopSubscribe(gameId, onRescan);
  const open = async () => {
    const result = await commands.openWorkshopBrowser(gameId, toolbarLabels());
    if (result.status === "error") toast.error(describeError(result.error));
  };
  return (
    <>
      <MenubarMenu>
        <MenubarTrigger>{t("toolbar.menu.workshop")}</MenubarTrigger>
        <MenubarContent>
          <MenubarItem onSelect={() => void open()}>{t("toolbar.browseWorkshop")}</MenubarItem>
          {steamCmdSupported && (
            <MenubarItem onSelect={downloadList.onOpen}>
              {t("toolbar.downloadList", { count: downloadList.count })}
            </MenubarItem>
          )}
          {steamCmdSupported && (
            <MenubarItem disabled={!scan} onSelect={() => setAcfOpen(true)}>
              {t("acf.menu")}
            </MenubarItem>
          )}
          {steamCmdSupported && <SteamCmdMenu />}
        </MenubarContent>
      </MenubarMenu>
      <SubscribeCollectionDialog subscription={subscription} />
      <AcfDialog
        gameId={gameId}
        scan={scan}
        open={acfOpen}
        onOpenChange={setAcfOpen}
        onRescan={onRescan}
      />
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
