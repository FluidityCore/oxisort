import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";

import { PortalDetails } from "@/components/portal/PortalDetails";
import { PortalResults } from "@/components/portal/PortalResults";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { usePortalDialog } from "@/hooks/usePortalDialog";
import type { PortalSearch } from "@/hooks/usePortalSearch";

type PortalDialogProps = {
  gameId: string;
  onOpenChange: (open: boolean) => void;
  /** Called after mods were installed, to scan the game again. */
  onInstalled: () => void;
};

/** Search the game's official mod portal, read about a mod and install it. */
export function PortalDialog({ gameId, onOpenChange, onInstalled }: PortalDialogProps) {
  const { t } = useTranslation();
  const { search, selected, select, details, install } = usePortalDialog(gameId, onInstalled);
  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent className="flex h-[85vh] flex-col gap-3 sm:max-w-5xl">
        <DialogHeader>
          <DialogTitle>{t("portal.title")}</DialogTitle>
          <DialogDescription>{t("portal.description")}</DialogDescription>
        </DialogHeader>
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
      </DialogContent>
    </Dialog>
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
