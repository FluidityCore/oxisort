import { useTranslation } from "react-i18next";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { useBlacklistQuestion } from "@/hooks/useBlacklistGuard";

/** Asks before downloading mods the Steam DB advises against. */
export function BlacklistDialog() {
  const { t } = useTranslation();
  const question = useBlacklistQuestion();
  return (
    <AlertDialog
      open={question !== null}
      onOpenChange={(open) => !open && question?.decide("cancel")}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("workshop.blacklist.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("workshop.blacklist.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="max-h-48 overflow-y-auto text-sm" aria-label={t("workshop.blacklist.list")}>
          {question?.items.map((item) => (
            <li key={item.remote_id} className="py-1">
              <span className="font-medium">{item.name}</span>
              <span className="text-muted-foreground"> ({item.remote_id})</span>
              {item.comment && <p className="text-muted-foreground">{item.comment}</p>}
            </li>
          ))}
        </ul>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction variant="outline" onClick={() => question?.decide("skip")}>
            {t("workshop.blacklist.skip")}
          </AlertDialogAction>
          <AlertDialogAction variant="destructive" onClick={() => question?.decide("download")}>
            {t("workshop.blacklist.download")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
