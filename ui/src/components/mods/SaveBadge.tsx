import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import type { SaveMark } from "@/lib/lastSave";

/** Says how a row's mod differs from the latest save; nothing when it doesn't. */
export function SaveBadge({ mark }: { mark: SaveMark | undefined }) {
  const { t } = useTranslation();
  if (!mark) return null;
  return (
    <Badge variant="outline" title={t(`lastSave.mark.${mark}Title`)} data-testid="save-mark">
      {t(`lastSave.mark.${mark}`)}
    </Badge>
  );
}
