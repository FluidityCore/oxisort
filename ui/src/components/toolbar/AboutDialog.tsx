import { useTranslation } from "react-i18next";

import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useAppVersion } from "@/hooks/useAppUpdate";

type AboutDialogProps = { open: boolean; onOpenChange: (open: boolean) => void };

export function AboutDialog({ open, onOpenChange }: AboutDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("toolbar.about.title")}</DialogTitle>
          <DialogDescription>{t("toolbar.about.description")}</DialogDescription>
        </DialogHeader>
        <AboutDetails />
      </DialogContent>
    </Dialog>
  );
}

function AboutDetails() {
  const { t } = useTranslation();
  const version = useAppVersion();
  return (
    <div className="space-y-1 text-sm">
      <p>{t("toolbar.about.version", { version })}</p>
      <p className="text-muted-foreground">{t("toolbar.about.license")}</p>
    </div>
  );
}
