import { StickyNote } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import type { ModNote } from "@/lib/types";

/** Tags shown after this many collapse into "+N". */
const SHOWN_TAGS = 3;

/** The small badges of a row: the mod's tags and a note icon when it has a comment. */
export function NoteBadges({ note }: { note: ModNote | undefined }) {
  const { t } = useTranslation();
  if (!note) return null;
  const extra = note.tags.length - SHOWN_TAGS;
  return (
    <>
      {note.tags.slice(0, SHOWN_TAGS).map((tag) => (
        <Badge key={tag} variant="outline" data-testid="row-tag">
          {tag}
        </Badge>
      ))}
      {extra > 0 && <Badge variant="outline">+{extra}</Badge>}
      {note.comment && (
        <span title={note.comment} data-testid="row-note">
          <StickyNote
            className="size-4 text-muted-foreground"
            aria-label={t("mods.notes.hasComment")}
          />
        </span>
      )}
    </>
  );
}
