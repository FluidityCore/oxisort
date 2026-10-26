import { LoaderCircle } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { AboutDialog } from "@/components/toolbar/AboutDialog";
import { MenubarContent, MenubarItem, MenubarMenu, MenubarTrigger } from "@/components/ui/menubar";
import { useAppUpdateCheck } from "@/hooks/useAppUpdate";

/** Looking for a newer Oxisort, and what it is. */
export function HelpMenu() {
  const { t } = useTranslation();
  const [aboutOpen, setAboutOpen] = useState(false);
  const { checking, check } = useAppUpdateCheck();
  return (
    <>
      <MenubarMenu>
        <MenubarTrigger>{t("toolbar.menu.help")}</MenubarTrigger>
        <MenubarContent>
          <MenubarItem disabled={checking} onSelect={() => void check()}>
            {checking && <LoaderCircle className="animate-spin" />}
            {t("toolbar.checkAppUpdate")}
          </MenubarItem>
          <MenubarItem onSelect={() => setAboutOpen(true)}>{t("toolbar.about.menu")}</MenubarItem>
        </MenubarContent>
      </MenubarMenu>
      <AboutDialog open={aboutOpen} onOpenChange={setAboutOpen} />
    </>
  );
}
