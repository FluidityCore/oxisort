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
import type { PendingSubscription } from "@/hooks/useWorkshopSubscribe";

type SubscribeCollectionDialogProps = {
  subscription: {
    pending: PendingSubscription | null;
    confirm: () => Promise<void>;
    cancel: () => void;
  };
};

/** Asks before subscribing to every item of a Workshop collection. */
export function SubscribeCollectionDialog({ subscription }: SubscribeCollectionDialogProps) {
  const { t } = useTranslation();
  const count = subscription.pending?.ids.length ?? 0;
  return (
    <AlertDialog
      open={subscription.pending !== null}
      onOpenChange={(open) => !open && subscription.cancel()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("workshop.subscribe.title", { count })}</AlertDialogTitle>
          <AlertDialogDescription>{t("workshop.subscribe.description")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
          <AlertDialogAction onClick={() => void subscription.confirm()}>
            {t("workshop.subscribe.confirm")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
