import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onGo: (line: number) => boolean;
};

export function LogGoToLine({ open, onOpenChange, onGo }: Props) {
  const { t } = useTranslation();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent onCloseAutoFocus={(event) => event.preventDefault()}>
        <DialogTitle>{t("log.goToLine")}</DialogTitle>
        <DialogDescription>{t("log.linePrompt")}</DialogDescription>
        <LineForm onGo={onGo} onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function LineForm({ onGo, onClose }: { onGo: Props["onGo"]; onClose: () => void }) {
  const { t } = useTranslation();
  const [line, setLine] = useState("");
  const [missing, setMissing] = useState(false);
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    if (onGo(Number(line))) onClose();
    else setMissing(true);
  };
  return (
    <form className="flex flex-col gap-3" onSubmit={submit}>
      <Input
        type="number"
        min={1}
        step={1}
        required
        autoFocus
        aria-label={t("log.lineNumbers")}
        aria-invalid={missing}
        value={line}
        onChange={(event) => {
          setLine(event.target.value);
          setMissing(false);
        }}
      />
      {missing && (
        <p role="alert" className="text-xs text-destructive">
          {t("log.lineNotVisible")}
        </p>
      )}
      <Button type="submit">{t("log.goToLine")}</Button>
    </form>
  );
}
