import { useTranslation } from "react-i18next";

import {
  MenubarItem,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
} from "@/components/ui/menubar";
import type { ToddsRun } from "@/hooks/useToddsRun";

/** Optimizes or deletes the textures of every active mod. Hidden for games that can't. */
export function TexturesMenu({ run, disabled }: { run: ToddsRun; disabled: boolean }) {
  const { t } = useTranslation();
  if (!run.supported) return null;
  return (
    <MenubarSub>
      <MenubarSubTrigger disabled={disabled}>{t("toolbar.textures.label")}</MenubarSubTrigger>
      <MenubarSubContent>
        <MenubarItem onSelect={run.optimizeActive}>{t("toolbar.textures.optimize")}</MenubarItem>
        <MenubarItem onSelect={run.optimizeAll}>{t("toolbar.textures.optimizeAll")}</MenubarItem>
        <MenubarItem onSelect={run.cleanActive}>{t("toolbar.textures.clean")}</MenubarItem>
      </MenubarSubContent>
    </MenubarSub>
  );
}
