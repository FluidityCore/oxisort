import { useState, type HTMLAttributes, type Ref } from "react";
import { ChevronDown, ChevronRight, Pencil, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Divider } from "@/lib/types";

export type DividerActions = {
  onRename: (id: string, name: string) => void;
  onRemove: (id: string) => void;
  onToggle: (id: string) => void;
};

export type DividerRowProps = DividerActions & {
  divider: Divider;
  collapsed: boolean;
  rowRef?: Ref<HTMLDivElement>;
  rowProps?: HTMLAttributes<HTMLDivElement>;
};

/** A named separator of the active list; its chevron hides the mods up to the next one. */
export function DividerRow(props: DividerRowProps) {
  const { divider, collapsed, rowRef, rowProps } = props;
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  const Chevron = collapsed ? ChevronRight : ChevronDown;
  const commit = (name: string) => {
    setEditing(false);
    const trimmed = name.trim();
    if (trimmed && trimmed !== divider.name) props.onRename(divider.id, trimmed);
  };
  return (
    <div
      ref={rowRef}
      {...rowProps}
      data-testid="divider-row"
      data-divider-id={divider.id}
      data-collapsed={collapsed}
      className="group flex h-9 cursor-default items-center gap-1 border-b bg-muted/60 px-2 text-sm font-medium select-none"
    >
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t(collapsed ? "mods.divider.expand" : "mods.divider.collapse", {
          name: divider.name,
        })}
        aria-expanded={!collapsed}
        onClick={() => props.onToggle(divider.id)}
      >
        <Chevron />
      </Button>
      {editing ? (
        <Input
          autoFocus
          defaultValue={divider.name}
          aria-label={t("mods.divider.nameLabel")}
          className="h-7 flex-1"
          onPointerDown={(event) => event.stopPropagation()}
          onBlur={(event) => commit(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") commit(event.currentTarget.value);
            if (event.key === "Escape") setEditing(false);
          }}
        />
      ) : (
        <span className="min-w-0 flex-1 truncate" onDoubleClick={() => setEditing(true)}>
          {divider.name}
        </span>
      )}
      <Button
        variant="ghost"
        size="icon-xs"
        className="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
        aria-label={t("mods.divider.rename", { name: divider.name })}
        onClick={() => setEditing(true)}
      >
        <Pencil />
      </Button>
      <Button
        variant="ghost"
        size="icon-xs"
        className="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
        aria-label={t("mods.divider.delete", { name: divider.name })}
        onClick={() => props.onRemove(divider.id)}
      >
        <Trash2 />
      </Button>
    </div>
  );
}
