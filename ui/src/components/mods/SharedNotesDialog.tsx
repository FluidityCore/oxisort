import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Virtuoso } from "react-virtuoso";
import { SharedNoteComparison } from "@/components/mods/SharedNoteComparison";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { SharedNotes } from "@/hooks/useSharedNotes";
import { resolveChanges, type NoteChange, type NoteResolution } from "@/lib/noteConflicts";
import type { ModsById, NotesById } from "@/lib/types";

type ReviewProps = { review: SharedNotes; mods: ModsById };

export function SharedNotesDialog({ review, mods }: ReviewProps) {
  const { t } = useTranslation();
  return (
    <Dialog
      open={review.pending !== null}
      onOpenChange={(open) => !open && !review.busy && review.close()}
    >
      <DialogContent
        className="flex h-[min(860px,calc(100vh-4rem))] w-[min(1200px,calc(100vw-4rem))] max-w-none flex-col sm:max-w-none"
        data-testid="shared-notes-review"
      >
        <DialogHeader>
          <DialogTitle>{t("toolbar.noteReview.title")}</DialogTitle>
          <DialogDescription>{t("toolbar.noteReview.help")}</DialogDescription>
        </DialogHeader>
        {review.pending && <ReviewBody review={review} mods={mods} changes={review.pending} />}
      </DialogContent>
    </Dialog>
  );
}

function ReviewBody({ review, mods, changes }: ReviewProps & { changes: NoteChange[] }) {
  const { t } = useTranslation();
  const [notes, setNotes] = useState<NotesById>(() => resolveChanges(changes, "mine"));
  const conflicts = changes.filter((change) => change.conflict);
  return (
    <>
      <fieldset disabled={review.busy} className="flex min-h-0 flex-1 flex-col gap-4">
        <ResolutionButtons
          onResolve={(resolution) => setNotes(resolveChanges(changes, resolution))}
        />
        <p className="text-xs text-muted-foreground">{t("toolbar.noteReview.unionHelp")}</p>
        <Virtuoso
          className="min-h-0 flex-1"
          data={conflicts}
          itemContent={(_, change) => (
            <SharedNoteComparison
              change={change}
              name={mods[change.id]?.name ?? change.id}
              note={notes[change.id]}
              onChange={(note) => setNotes((current) => ({ ...current, [change.id]: note }))}
            />
          )}
        />
      </fieldset>
      <DialogFooter>
        <Button variant="outline" disabled={review.busy} onClick={review.close}>
          {t("common.cancel")}
        </Button>
        <Button disabled={review.busy} onClick={() => void review.confirm(notes)}>
          {t("toolbar.exchange.apply")}
        </Button>
      </DialogFooter>
    </>
  );
}

function ResolutionButtons({ onResolve }: { onResolve: (resolution: NoteResolution) => void }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap gap-2">
      {(["mine", "shared", "union"] as const).map((resolution) => (
        <Button key={resolution} variant="outline" onClick={() => onResolve(resolution)}>
          {t(`toolbar.noteReview.use_${resolution}`)}
        </Button>
      ))}
    </div>
  );
}
