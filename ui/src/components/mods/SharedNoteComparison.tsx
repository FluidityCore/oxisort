import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { MOD_COLORS, swatch } from "@/lib/modColors";
import { toggleNoteTag, type NoteChange } from "@/lib/noteConflicts";
import type { ModNote } from "@/lib/types";

type ComparisonProps = {
  change: NoteChange;
  name: string;
  note: ModNote;
  onChange: (note: ModNote) => void;
};

export function SharedNoteComparison({ change, name, note, onChange }: ComparisonProps) {
  const { t } = useTranslation();
  const tags = [...new Set([...change.before.tags, ...change.after.tags])];
  return (
    <article className="mb-4 space-y-3 rounded-lg border p-4 text-sm">
      <h3 className="font-medium break-words">
        {name} <span className="text-xs text-muted-foreground">{change.id}</span>
      </h3>
      <div className="grid grid-cols-2 gap-4">
        <NoteSide
          label={t("toolbar.noteReview.mine")}
          value={change.before}
          selected={note}
          onChange={onChange}
        />
        <NoteSide
          label={t("toolbar.noteReview.shared")}
          value={change.after}
          selected={note}
          onChange={onChange}
        />
      </div>
      <div role="group" aria-label={t("mods.notes.title")} className="flex flex-wrap gap-3">
        {tags.map((tag) => (
          <TagChoice
            key={tag}
            tag={tag}
            original={change.before.tags.includes(tag)}
            note={note}
            onChange={onChange}
          />
        ))}
      </div>
      <p className="whitespace-pre-wrap break-words text-muted-foreground">
        {t("toolbar.noteReview.resultComment")}: {note.comment || t("toolbar.noteReview.empty")}
      </p>
    </article>
  );
}

type SideProps = {
  label: string;
  value: ModNote;
  selected: ModNote;
  onChange: (note: ModNote) => void;
};

function NoteSide({ label, value, selected, onChange }: SideProps) {
  const { t } = useTranslation();
  const color = MOD_COLORS.find((color) => color === value.color);
  return (
    <section className="min-w-0 space-y-2 rounded-md bg-muted/40 p-3" aria-label={label}>
      <h4 className="font-medium">{label}</h4>
      <p className="break-words">{value.tags.join(", ") || t("toolbar.noteReview.empty")}</p>
      <Button
        variant="outline"
        className="h-auto w-full justify-start whitespace-normal"
        aria-pressed={selected.color === value.color}
        onClick={() => onChange({ ...selected, color: value.color })}
      >
        <span
          className="size-3 shrink-0 rounded-full border"
          style={{ backgroundColor: swatch(value.color) }}
          aria-hidden="true"
        />
        {t("mods.notes.color")}: {color ? t(`mods.colors.${color}`) : t("mods.notes.clear")}
      </Button>
      <Button
        variant="outline"
        className="h-auto w-full flex-col items-start text-start whitespace-normal"
        aria-pressed={selected.comment === value.comment}
        onClick={() => onChange({ ...selected, comment: value.comment })}
      >
        <span className="text-xs text-muted-foreground">{t("mods.notes.comment")}</span>
        <span className="max-w-full whitespace-pre-wrap break-words">
          {value.comment || t("toolbar.noteReview.empty")}
        </span>
      </Button>
    </section>
  );
}

type TagProps = Pick<ComparisonProps, "note" | "onChange"> & { tag: string; original: boolean };

function TagChoice({ tag, original, note, onChange }: TagProps) {
  const { t } = useTranslation();
  const checked = note.tags.includes(tag);
  const action = !checked ? "remove" : original ? "keep" : "add";
  return (
    <label className="flex cursor-pointer items-center gap-2 rounded-md border px-2 py-1">
      <Checkbox checked={checked} onCheckedChange={() => onChange(toggleNoteTag(note, tag))} />
      <span className="break-all">{tag}</span>
      <span className="text-xs text-muted-foreground">{t(`toolbar.noteReview.${action}`)}</span>
    </label>
  );
}
