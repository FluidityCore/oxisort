import { t } from "i18next";
import { toast } from "sonner";

/** Copies `text` to the clipboard and says what was copied. */
export async function copyText(text: string, what: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast.success(t("app.clipboard.copied", { what }));
  } catch {
    toast.error(t("app.clipboard.failed"));
  }
}
