import { Bookmark, BookmarkX } from "lucide-react";
import { useTranslation } from "react-i18next";

import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useLogEntryActions } from "@/hooks/useLogEntryActions";
import type { useLogView } from "@/hooks/useLogView";
import type { LogRow } from "@/lib/logRows";
import { cn } from "@/lib/utils";

type Props = { view: ReturnType<typeof useLogView>; row: LogRow; children: React.ReactNode };

export function LogEntryMenu({ view, row, children }: Props) {
  const pinned = view.bookmarks.ids.has(row.entryId);
  const toggle = () => view.bookmarks.toggle(row.entryId);
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>
        <div
          className="group relative"
          tabIndex={0}
          onClick={() => view.selectEntry(row.entryId)}
          onFocus={() => view.selectEntry(row.entryId)}
          onContextMenu={() => view.selectEntry(row.entryId)}
        >
          {children}
          <BookmarkButton pinned={pinned} onClick={toggle} />
        </div>
      </ContextMenuTrigger>
      <EntryMenuItems view={view} row={row} />
    </ContextMenu>
  );
}

function EntryMenuItems({ view, row }: Omit<Props, "children">) {
  const { t } = useTranslation();
  const actions = useLogEntryActions(view, row);
  const pinned = view.bookmarks.ids.has(row.entryId);
  const toggle = () => view.bookmarks.toggle(row.entryId);
  return (
    <ContextMenuContent>
      <ContextMenuItem onSelect={() => void actions.copy(false)}>
        {t("log.copyLine")}
      </ContextMenuItem>
      <ContextMenuItem onSelect={() => void actions.copy(true)}>
        {t("log.copyTrace")}
      </ContextMenuItem>
      <ContextMenuItem onSelect={toggle}>
        {t(pinned ? "log.removeBookmark" : "log.addBookmark")}
      </ContextMenuItem>
      {actions.modId && (
        <ContextMenuItem onSelect={() => view.filter.setModId(actions.modId ?? "")}>
          {t("log.filterThisMod")}
        </ContextMenuItem>
      )}
      <ContextMenuItem onSelect={actions.search}>{t("log.searchThisText")}</ContextMenuItem>
      <ContextMenuItem onSelect={actions.similar}>{t("log.onlySimilar")}</ContextMenuItem>
    </ContextMenuContent>
  );
}

function BookmarkButton({ pinned, onClick }: { pinned: boolean; onClick: () => void }) {
  const { t } = useTranslation();
  const Icon = pinned ? BookmarkX : Bookmark;
  const label = `${t(pinned ? "log.removeBookmark" : "log.addBookmark")} (Ctrl+B)`;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <button
          type="button"
          aria-label={label}
          aria-pressed={pinned}
          onClick={onClick}
          className={cn(
            "sticky right-1 float-right -mt-4 rounded bg-background p-0.5 text-primary opacity-0 group-hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring",
            pinned && "opacity-100",
          )}
        >
          <Icon className="size-3" />
        </button>
      </TooltipTrigger>
      <TooltipContent>
        <p>{label}</p>
        <p>{t("log.previousBookmark")}: Shift+F2</p>
        <p>{t("log.nextBookmark")}: F2</p>
      </TooltipContent>
    </Tooltip>
  );
}
