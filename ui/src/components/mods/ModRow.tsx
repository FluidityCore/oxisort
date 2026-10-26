import type { HTMLAttributes, MouseEvent, Ref } from "react";
import { ArrowLeft, ArrowRight } from "lucide-react";
import { useTranslation } from "react-i18next";

import { IssueIcon } from "@/components/mods/IssueIcon";
import { NoteBadges } from "@/components/mods/NoteBadges";
import { TranslationIcon } from "@/components/mods/TranslationIcon";
import { Button } from "@/components/ui/button";
import { swatch } from "@/lib/modColors";
import type { Issue, Mod, ModNote } from "@/lib/types";
import type { SelectMode } from "@/state/modListReducer";

export type ToggleDirection = "activate" | "deactivate";

export type ModRowProps = {
  mod: Mod;
  position?: number;
  issues: Issue[] | undefined;
  /** The user's color, tags and comment for this mod, if any. */
  note?: ModNote;
  /** Names of this mod's installed translations, when the status is shown. */
  translations?: string[];
  selected: boolean;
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
  translations,
  selected,
  toggle,
  onSelect,
  onToggle,
  rowRef,
  rowProps,
}: ModRowProps) {
  const { t } = useTranslation();
  const ToggleIcon = toggle === "activate" ? ArrowRight : ArrowLeft;
  return (
    <div
      ref={rowRef}
      {...rowProps}
      onClick={(event) => onSelect(selectMode(event))}
      onDoubleClick={onToggle}
      data-selected={selected}
      data-testid="mod-row"
      data-mod-id={mod.id.id}
      data-color={note?.color ?? undefined}
      style={{ ...rowProps?.style, borderLeft: accent(note) }}
      className="group flex h-9 cursor-default items-center gap-2 border-b px-2 text-sm select-none hover:bg-muted data-[selected=true]:bg-accent"
    >
      {position !== undefined && (
        <span className="w-6 shrink-0 text-right text-xs text-muted-foreground">{position}</span>
      )}
      <span className="min-w-0 flex-1 truncate">{mod.name}</span>
      <NoteBadges note={note} />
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
}
