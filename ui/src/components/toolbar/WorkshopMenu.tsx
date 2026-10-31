import { useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { AcfDialog } from "@/components/workshop/AcfDialog";
import { ExportCollectionDialog } from "@/components/workshop/ExportCollectionDialog";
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
  activeIds: string[];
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
export function WorkshopMenu(props: WorkshopMenuProps) {
  const { gameId, activeIds, scan, onRescan } = props;
  const [acfOpen, setAcfOpen] = useState(false);
  const [exportOpen, setExportOpen] = useState(false);
  const subscription = useWorkshopSubscribe(gameId, onRescan);
  return (
    <>
      <WorkshopActions
        {...props}
        onAcf={() => setAcfOpen(true)}
        onExport={() => setExportOpen(true)}
      />
      <SubscribeCollectionDialog subscription={subscription} />
      {exportOpen && (
        <ExportCollectionDialog
          key={gameId}
          gameId={gameId}
          activeIds={activeIds}
          onClose={() => setExportOpen(false)}
        />
      )}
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

type WorkshopActionsProps = WorkshopMenuProps & { onAcf: () => void; onExport: () => void };

function WorkshopActions(props: WorkshopActionsProps) {
  const { t } = useTranslation();
  const open = async () => {
    const result = await commands.openWorkshopBrowser(props.gameId, toolbarLabels());
    if (result.status === "error") toast.error(describeError(result.error));
  };
  return (
    <MenubarMenu>
      <MenubarTrigger>{t("toolbar.menu.workshop")}</MenubarTrigger>
      <MenubarContent>
        <MenubarItem onSelect={() => void open()}>{t("toolbar.browseWorkshop")}</MenubarItem>
        {props.steamCmdSupported && <SteamWorkshopActions {...props} />}
      </MenubarContent>
    </MenubarMenu>
  );
}

function SteamWorkshopActions({
  scan,
  activeIds,
  downloadList,
  onAcf,
  onExport,
}: WorkshopActionsProps) {
  const { t } = useTranslation();
  return (
    <>
      <MenubarItem disabled={!scan || activeIds.length === 0} onSelect={onExport}>
        {t("workshop.export.menu")}
      </MenubarItem>
      <MenubarItem onSelect={downloadList.onOpen}>
        {t("toolbar.downloadList", { count: downloadList.count })}
      </MenubarItem>
      <MenubarItem disabled={!scan} onSelect={onAcf}>
        {t("acf.menu")}
      </MenubarItem>
      <SteamCmdMenu />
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
