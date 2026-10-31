import { useTranslation } from "react-i18next";
import { MenubarItem, MenubarSeparator } from "@/components/ui/menubar";
import type { ModExchange } from "@/hooks/useModExchange";

export function ModExchangeItems({
  exchange,
  disabled,
}: {
  exchange: ModExchange;
  disabled: boolean;
}) {
  const { t } = useTranslation();
  return (
    <>
      <MenubarSeparator />
      <MenubarItem
        disabled={disabled || exchange.busy}
        onSelect={() => void exchange.exportContext("json")}
      >
        {t("toolbar.exchange.json")}
      </MenubarItem>
      <MenubarItem
        disabled={disabled || exchange.busy}
        onSelect={() => void exchange.exportContext("markdown")}
      >
        {t("toolbar.exchange.markdown")}
      </MenubarItem>
      <MenubarItem disabled={disabled || exchange.busy} onSelect={() => void exchange.preview()}>
        {t("toolbar.exchange.import")}
      </MenubarItem>
    </>
  );
}
