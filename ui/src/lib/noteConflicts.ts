import type { ModNote, NotesById } from "./types";

export type NoteResolution = "mine" | "shared" | "union";
export type NoteChange = { id: string; before: ModNote; after: ModNote; conflict: boolean };
export const EMPTY_NOTE: ModNote = { tags: [], color: null, comment: "" };

/** Tag order has no meaning when comparing annotations. */
export function sameNote(left: ModNote, right: ModNote): boolean {
  const tags = new Set(left.tags);
  return (
    left.color === right.color &&
    left.comment === right.comment &&
    tags.size === new Set(right.tags).size &&
    right.tags.every((tag) => tags.has(tag))
  );
}

/** Only changed incoming notes participate; unrelated local annotations stay untouched. */
export function noteChanges(mine: NotesById, shared: NotesById): NoteChange[] {
  return Object.entries(shared).flatMap(([id, after]) => {
    const before = mine[id] ?? EMPTY_NOTE;
    return sameNote(before, after)
      ? []
      : [{ id, before, after, conflict: !sameNote(before, EMPTY_NOTE) }];
  });
}

/** Union keeps the local color, includes both comments and deduplicates tags. */
export function resolveNote(change: NoteChange, resolution: NoteResolution): ModNote {
  const { before, after } = change;
  if (resolution !== "union") return resolution === "mine" ? before : after;
  const comments = [...new Set([before.comment, after.comment].filter(Boolean))];
  return {
    tags: [...new Set([...before.tags, ...after.tags])],
    color: before.color ?? after.color,
    comment: comments.join("\n\n"),
  };
}

export function resolveChanges(changes: NoteChange[], resolution: NoteResolution): NotesById {
  return Object.fromEntries(
    changes.map((change) => [
      change.id,
      resolveNote(change, change.conflict ? resolution : "shared"),
    ]),
  );
}

export function toggleNoteTag(note: ModNote, tag: string): ModNote {
  const tags = note.tags.includes(tag)
    ? note.tags.filter((kept) => kept !== tag)
    : [...note.tags, tag];
  return { ...note, tags };
}
