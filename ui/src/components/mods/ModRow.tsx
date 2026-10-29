import type { HTMLAttributes, MouseEvent, Ref } from "react";
import { ArrowLeft, ArrowRight } from "lucide-react";
import { useTranslation } from "react-i18next";

import { IssueIcon } from "@/components/mods/IssueIcon";
import { LoadTimeBadge } from "@/components/mods/LoadTimeBadge";
import { ModTooltip } from "@/components/mods/ModTooltip";
import { NoteBadges } from "@/components/mods/NoteBadges";
import { RecentBadge } from "@/components/mods/RecentBadge";
import { SaveBadge } from "@/components/mods/SaveBadge";
import { TranslationIcon } from "@/components/mods/TranslationIcon";
import { Button } from "@/components/ui/button";
import type { SaveMark } from "@/lib/lastSave";
import { swatch } from "@/lib/modColors";
import type { RecentMark } from "@/lib/recentUpdates";
import type { FolderStats, Issue, Mod, ModNote } from "@/lib/types";
import type { SelectMode } from "@/state/modListReducer";

export type ToggleDirection = "activate" | "deactivate";

export type ModRowProps = {
  mod: Mod;
  position?: number;
  issues: Issue[] | undefined;
  /** The user's color, tags and comment for this mod, if any. */
  note?: ModNote;
  /** How the mod differs from the latest save, when that is compared. */
  saveMark?: SaveMark;
  /** Set when the mod was updated recently. */
  recent?: RecentMark;
  /** Names of this mod's installed translations, when the status is shown. */
  translations?: string[];
  /** Folder size and newest file time of the mod, once measured. */
  stats?: FolderStats;
  /** Keeps the hover tooltip closed, e.g. while a drag is in progress. */
  tooltipDisabled?: boolean;
  selected: boolean;
  /** Shown faded, for a mod that a filter would hide if hiding were on. */
  dimmed?: boolean;
  toggle: ToggleDirection;
  onSelect: (mode: SelectMode) => void;
  onToggle: () => void;
  rowRef?: Ref<HTMLDivElement>;
  rowProps?: HTMLAttributes<HTMLDivElement>;
};

/** Ctrl (or Cmd) toggles a mod, Shift extends to a range, a plain click selects one. */
function selectMode(event: MouseEvent): SelectMode {
  if (event.ctrlKey || event.metaKey) return "toggle";
  return event.shiftKey ? "range" : "replace";
}

/** The colored left edge of a row; `undefined` when the mod has no color. */
function accent(note: ModNote | undefined): string | undefined {
  const color = swatch(note?.color);
  return color ? `4px solid ${color}` : undefined;
}

export function ModRow({
  mod,
  position,
  issues,
  note,
  saveMark,
  recent,
  translations,
  stats,
  tooltipDisabled = false,
  selected,
  dimmed = false,
  toggle,
  onSelect,
  onToggle,
  rowRef,
  rowProps,
}: ModRowProps) {
  const { t } = useTranslation();
  const ToggleIcon = toggle === "activate" ? ArrowRight : ArrowLeft;
  const row = (
    <div
      ref={rowRef}
      {...rowProps}
      onClick={(event) => onSelect(selectMode(event))}
      onDoubleClick={onToggle}
      data-selected={selected}
      data-dimmed={dimmed || undefined}
      data-testid="mod-row"
      data-mod-id={mod.id.id}
      data-color={note?.color ?? undefined}
      style={{ ...rowProps?.style, borderLeft: accent(note) }}
      className="group flex h-9 cursor-default items-center gap-2 border-b px-2 text-sm select-none hover:bg-muted data-[dimmed=true]:opacity-40 data-[selected=true]:bg-accent"
    >
      {position !== undefined && (
        <span className="w-6 shrink-0 text-right text-xs text-muted-foreground">{position}</span>
      )}
      <span className="min-w-0 flex-1 truncate">{mod.name}</span>
      <NoteBadges note={note} />
      <LoadTimeBadge modId={mod.id.id} />
      <SaveBadge mark={saveMark} />
      <RecentBadge recent={recent} />
      <TranslationIcon names={translations} />
      <IssueIcon issues={issues} />
      <Button
        variant="ghost"
        size="icon-xs"
        className="opacity-0 group-hover:opacity-100"
        aria-label={t(toggle === "activate" ? "mods.row.activate" : "mods.row.deactivate", {
          name: mod.name,
        })}
        onClick={(event) => {
          event.stopPropagation();
          onToggle();
        }}
      >
        <ToggleIcon />
      </Button>
    </div>
  );
  return (
    <ModTooltip mod={mod} stats={stats} disabled={tooltipDisabled}>
      {row}
    </ModTooltip>
  );
}
