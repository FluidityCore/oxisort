import type { HTMLAttributes, Ref } from "react";
import { ArrowLeft, ArrowRight } from "lucide-react";

import { IssueIcon } from "@/components/mods/IssueIcon";
import { Button } from "@/components/ui/button";
import type { Issue, Mod } from "@/lib/types";

export type ToggleDirection = "activate" | "deactivate";

export type ModRowProps = {
  mod: Mod;
  position?: number;
  issues: Issue[] | undefined;
  selected: boolean;
  toggle: ToggleDirection;
  onSelect: () => void;
  onToggle: () => void;
  rowRef?: Ref<HTMLDivElement>;
  rowProps?: HTMLAttributes<HTMLDivElement>;
};

export function ModRow({
  mod,
  position,
  issues,
  selected,
  toggle,
  onSelect,
  onToggle,
  rowRef,
  rowProps,
}: ModRowProps) {
  const ToggleIcon = toggle === "activate" ? ArrowRight : ArrowLeft;
  return (
    <div
      ref={rowRef}
      {...rowProps}
      onClick={onSelect}
      onDoubleClick={onToggle}
      data-selected={selected}
      data-testid="mod-row"
      data-mod-id={mod.id.id}
      className="group flex h-9 cursor-default items-center gap-2 border-b px-2 text-sm select-none hover:bg-muted data-[selected=true]:bg-accent"
    >
      {position !== undefined && (
        <span className="w-6 shrink-0 text-right text-xs text-muted-foreground">{position}</span>
      )}
      <span className="min-w-0 flex-1 truncate">{mod.name}</span>
      <IssueIcon issues={issues} />
      <Button
        variant="ghost"
        size="icon-xs"
        className="opacity-0 group-hover:opacity-100"
        aria-label={toggle === "activate" ? `Activate ${mod.name}` : `Deactivate ${mod.name}`}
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
