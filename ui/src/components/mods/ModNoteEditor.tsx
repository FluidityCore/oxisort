import { useState } from "react";
import { X } from "lucide-react";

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
  return (
    <section aria-label="Notes" className="flex flex-col gap-2 rounded-md border p-2">
      <h3 className="text-xs font-medium">Notes</h3>
      <ColorPicker color={note.color} onPick={(color) => onChange({ ...note, color })} />
      <Tags tags={note.tags} onChange={(tags) => onChange({ ...note, tags })} />
      <Comment
        key={note.comment}
        comment={note.comment}
        onCommit={(comment) => onChange({ ...note, comment })}
      />
    </section>
  );
}

function ColorPicker(props: { color: string | null; onPick: (color: string | null) => void }) {
  return (
    <div role="group" aria-label="Color" className="flex flex-wrap items-center gap-1">
      {MOD_COLORS.map((color) => (
        <button
          key={color}
          type="button"
          aria-label={`Color ${color}`}
          aria-pressed={props.color === color}
          onClick={() => props.onPick(props.color === color ? null : color)}
          style={{ backgroundColor: swatch(color) }}
          className="size-5 rounded-full border border-background ring-offset-1 ring-offset-background outline-none focus-visible:ring-2 focus-visible:ring-ring aria-pressed:ring-2 aria-pressed:ring-foreground"
        />
      ))}
      {props.color && (
        <Button variant="ghost" size="xs" onClick={() => props.onPick(null)}>
          Clear
        </Button>
      )}
    </div>
  );
}

function Tags(props: { tags: string[]; onChange: (tags: string[]) => void }) {
  const [draft, setDraft] = useState("");
  const add = () => {
    const tag = draft.trim();
    setDraft("");
    if (tag && !props.tags.includes(tag)) props.onChange([...props.tags, tag]);
  };
  return (
    <div className="flex flex-col gap-1">
      <div className="flex flex-wrap gap-1">
        {props.tags.map((tag) => (
          <Badge key={tag} variant="secondary" data-testid="note-tag">
            {tag}
            <button
              type="button"
              aria-label={`Remove tag ${tag}`}
              onClick={() => props.onChange(props.tags.filter((other) => other !== tag))}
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
        placeholder="Add a tag…"
        aria-label="New tag"
        className="h-7"
      />
    </div>
  );
}

/** Edited locally and saved when the field loses focus. */
function Comment(props: { comment: string; onCommit: (comment: string) => void }) {
  const [text, setText] = useState(props.comment);
  return (
    <textarea
      value={text}
      onChange={(event) => setText(event.target.value)}
      onBlur={() => text !== props.comment && props.onCommit(text)}
      placeholder="Comment…"
      aria-label="Comment"
      rows={3}
      className="w-full resize-y rounded-lg border border-input bg-transparent px-2.5 py-1 text-xs outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
    />
  );
}
