import { CloudDownload, LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";

type UpdatesButtonProps = { checking: boolean; disabled: boolean; onCheck: () => void };

/** Looks for newer versions of the installed mods. */
export function UpdatesButton({ checking, disabled, onCheck }: UpdatesButtonProps) {
  const { t } = useTranslation();
  return (
    <Button variant="outline" size="sm" onClick={onCheck} disabled={disabled || checking}>
      {checking ? <LoaderCircle className="animate-spin" /> : <CloudDownload />}{" "}
      {t("toolbar.checkUpdates")}
    </Button>
  );
}
