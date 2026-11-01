import { useTranslation } from "react-i18next";

import type { PatchState } from "@/bindings";
import { Badge } from "@/components/ui/badge";

const VARIANT = {
  ok: "outline",
  review: "secondary",
  broken: "destructive",
  missingTargets: "outline",
} as const satisfies Record<PatchState, "outline" | "secondary" | "destructive">;

/** A patch's state in one word: fine, to review after an update, broken or without targets. */
export function PatchStateBadge({ state }: { state: PatchState }) {
  const { t } = useTranslation();
  return (
    <Badge variant={VARIANT[state]} className="shrink-0" data-testid="patch-state">
      {t(`patches.state.${state}`)}
    </Badge>
  );
}
