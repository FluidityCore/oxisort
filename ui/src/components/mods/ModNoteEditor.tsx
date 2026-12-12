import { useEffect, useRef, useState } from "react";
import { X } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { MOD_COLORS, swatch } from "@/lib/modColors";
import type { ModNote } from "@/lib/types";

export const NO_NOTE: ModNote = { color: null, tags: [], comment: "" };

type ModNoteEditorProps = {
  /** The mod's note as saved; `undefined` when it has none. */
  note: ModNote | undefined;
  /** Saves the whole new note. */
  onChange: (note: ModNote) => void;
};

/** Edits the color, tags and comment of one mod; every change is saved right away. */
export function ModNoteEditor({ note = NO_NOTE, onChange }: ModNoteEditorProps) {
  const { t } = useTranslation();
  // The note as the last edit left it: a quick second edit must build on the first, not on the
  // note as saved so far, or it would undo it.
  const latest = useRef(note);
  useEffect(() => {
    latest.current = note;
  }, [note]);
  const change = (patch: Partial<ModNote>) => {
    latest.current = { ...latest.current, ...patch };
    onChange(latest.current);
  };
  return (
    <section
      aria-label={t("mods.notes.title")}
      className="flex flex-col gap-2 rounded-md border p-2"
    >
      <h3 className="text-xs font-medium">{t("mods.notes.title")}</h3>
      <ColorPicker color={note.color} onPick={(color) => change({ color })} />
      <Tags tags={note.tags} onChange={(update) => change({ tags: update(latest.current.tags) })} />
      <Comment
        key={note.comment}
        comment={note.comment}
        onCommit={(comment) => change({ comment })}
      />
    </section>
  );
}

function ColorPicker(props: { color: string | null; onPick: (color: string | null) => void }) {
  const { t } = useTranslation();
  return (
    <div
      role="group"
      aria-label={t("mods.notes.color")}
      className="flex flex-wrap items-center gap-1"
    >
      {MOD_COLORS.map((color) => (
        <button
          key={color}
          type="button"
          aria-label={t("mods.notes.colorOption", { color: t(`mods.colors.${color}`) })}
          aria-pressed={props.color === color}
          onClick={() => props.onPick(props.color === color ? null : color)}
          style={{ backgroundColor: swatch(color) }}
          className="size-5 rounded-full border border-background ring-offset-1 ring-offset-background outline-none focus-visible:ring-2 focus-visible:ring-ring aria-pressed:ring-2 aria-pressed:ring-foreground"
        />
      ))}
      {props.color && (
        <Button variant="ghost" size="xs" onClick={() => props.onPick(null)}>
          {t("mods.notes.clear")}
        </Button>
      )}
    </div>
  );
}

/** `onChange` gets how to change the tags, applied to the latest ones: a tag added right after
 * another, before the first is saved, must not drop it. */
function Tags(props: { tags: string[]; onChange: (update: (tags: string[]) => string[]) => void }) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState("");
  const add = () => {
    const tag = draft.trim();
    setDraft("");
    if (tag) props.onChange((tags) => (tags.includes(tag) ? tags : [...tags, tag]));
  };
  return (
    <div className="flex flex-col gap-1">
      <div className="flex flex-wrap gap-1">
        {props.tags.map((tag) => (
          <Badge key={tag} variant="secondary" data-testid="note-tag">
            {tag}
            <button
              type="button"
              aria-label={t("mods.notes.removeTag", { tag })}
              onClick={() => props.onChange((tags) => tags.filter((other) => other !== tag))}
            >
              <X />
            </button>
          </Badge>
        ))}
      </div>
      <Input
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          add();
        }}
        onBlur={add}
        placeholder={t("mods.notes.addTag")}
        aria-label={t("mods.notes.newTag")}
        className="h-7"
      />
    </div>
  );
}

/** Edited locally and saved when the field loses focus. */
function Comment(props: { comment: string; onCommit: (comment: string) => void }) {
  const { t } = useTranslation();
  const [text, setText] = useState(props.comment);
  return (
    <textarea
      value={text}
      onChange={(event) => setText(event.target.value)}
      onBlur={() => text !== props.comment && props.onCommit(text)}
      placeholder={t("mods.notes.commentPlaceholder")}
      aria-label={t("mods.notes.comment")}
      rows={3}
      className="w-full resize-y rounded-lg border border-input bg-transparent px-2.5 py-1 text-xs outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
    />
  );
}
