import { Upload } from "lucide-react";
import { useTranslation } from "react-i18next";

/** Covers the window while .zip files are dragged over it. */
export function DropOverlay() {
  const { t } = useTranslation();
  return (
    <div
      role="status"
      className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-background/80"
    >
      <div className="flex items-center gap-3 rounded-xl border-2 border-dashed border-primary bg-card px-8 py-6 text-lg shadow-lg">
        <Upload aria-hidden="true" />
        {t("portal.dropOverlay")}
      </div>
    </div>
  );
}
