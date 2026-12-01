import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";

import { PortalDetails } from "@/components/portal/PortalDetails";
import { PortalResults } from "@/components/portal/PortalResults";
import { PortalUpdatesTab } from "@/components/portal/PortalUpdates";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { usePortalDialog, type PortalTab } from "@/hooks/usePortalDialog";
import type { PortalSearch } from "@/hooks/usePortalSearch";

type PortalDialogProps = {
  gameId: string;
  /** The tab to open on. */
  tab: PortalTab;
  onOpenChange: (open: boolean) => void;
  /** Called after mods were installed, to scan the game again. */
  onInstalled: () => void;
};

/** Search the game's official mod portal, read about a mod, install it and update the installed ones. */
export function PortalDialog({ gameId, tab, onOpenChange, onInstalled }: PortalDialogProps) {
  const { t } = useTranslation();
  const portal = usePortalDialog(gameId, onInstalled, tab);
  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent className="flex h-[85vh] flex-col gap-3 sm:max-w-5xl">
        <DialogHeader>
          <DialogTitle>{t("portal.title")}</DialogTitle>
          <DialogDescription>{t("portal.description")}</DialogDescription>
        </DialogHeader>
        <Tabs value={portal.tab} onValueChange={(next) => portal.show(next as PortalTab)}>
          <TabsList variant="line">
            <TabsTrigger value="search">{t("portal.tabs.search")}</TabsTrigger>
            <TabsTrigger value="updates">{t("portal.tabs.updates")}</TabsTrigger>
          </TabsList>
        </Tabs>
        {portal.tab === "search" ? <SearchTab portal={portal} /> : <UpdatesTab portal={portal} />}
      </DialogContent>
    </Dialog>
  );
}

type TabProps = { portal: ReturnType<typeof usePortalDialog> };

function SearchTab({ portal }: TabProps) {
  const { search, selected, select, details, install } = portal;
  return (
    <>
      <SearchBar search={search} />
      <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,2fr)_minmax(0,3fr)] gap-4">
        <PortalResults search={search} selected={selected} onSelect={select} />
        <PortalDetails
          name={selected}
          outcome={details.outcome}
          loading={details.loading}
          install={install}
        />
      </div>
    </>
  );
}

function UpdatesTab({ portal }: TabProps) {
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <PortalUpdatesTab updates={portal.updates} install={portal.install} />
    </div>
  );
}

function SearchBar({ search }: { search: PortalSearch }) {
  const { t } = useTranslation();
  return (
    <div className="flex gap-2">
      <Input
        type="search"
        autoFocus
        aria-label={t("portal.searchLabel")}
        placeholder={t("portal.searchPlaceholder")}
        value={search.input}
        onChange={(event) => search.setInput(event.target.value)}
      />
      <Button
        variant="outline"
        size="icon"
        aria-label={t("portal.refresh")}
        title={t("portal.refresh")}
        disabled={search.loading}
        onClick={search.refresh}
      >
        <RefreshCw />
      </Button>
    </div>
  );
}
