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
  const count = subscription.pending?.ids.length ?? 0;
  return (
    <AlertDialog
      open={subscription.pending !== null}
      onOpenChange={(open) => !open && subscription.cancel()}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Subscribe to {count} mods?</AlertDialogTitle>
          <AlertDialogDescription>
            This page is a collection. Steam will download all of its items.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={() => void subscription.confirm()}>
            Subscribe
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
