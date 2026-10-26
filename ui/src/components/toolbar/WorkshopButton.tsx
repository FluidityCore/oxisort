import { Store } from "lucide-react";
import { toast } from "sonner";

import { commands } from "@/bindings";
import { SubscribeCollectionDialog } from "@/components/workshop/SubscribeCollectionDialog";
import { Button } from "@/components/ui/button";
import { useWorkshopSubscribe } from "@/hooks/useWorkshopSubscribe";
import { describeError } from "@/lib/messages";

type WorkshopButtonProps = { gameId: string; onRescan: () => void };

/**
 * Opens the Workshop browser window, and handles the Subscribe requests it
 * sends back (the toolbar is always mounted, so it can listen for them).
 */
export function WorkshopButton({ gameId, onRescan }: WorkshopButtonProps) {
  const subscription = useWorkshopSubscribe(gameId, onRescan);
  const open = async () => {
    const result = await commands.openWorkshopBrowser(gameId);
    if (result.status === "error") toast.error(describeError(result.error));
  };
  return (
    <>
      <Button variant="outline" size="sm" onClick={() => void open()}>
        <Store /> Browse Workshop
      </Button>
      <SubscribeCollectionDialog subscription={subscription} />
    </>
  );
}
