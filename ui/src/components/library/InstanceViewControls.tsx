import { useTranslation } from "react-i18next";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { useInstanceView } from "@/hooks/useInstanceView";
import { INSTANCE_ORDERS } from "@/lib/instanceView";

export function InstanceViewControls(view: ReturnType<typeof useInstanceView>) {
  const { t } = useTranslation();
  return (
    <div className="mb-5 flex flex-wrap items-center gap-3">
      <Input
        type="search"
        className="max-w-sm"
        aria-label={t("instances.search")}
        placeholder={t("instances.search")}
        value={view.query}
        onChange={(event) => view.setQuery(event.target.value)}
      />
      <Select value={view.order} onValueChange={view.changeOrder}>
        <SelectTrigger aria-label={t("instances.order.label")}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {INSTANCE_ORDERS.map((order) => (
            <SelectItem key={order} value={order}>
              {t(`instances.order.${order}`)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {!view.reorderable && (
        <p className="text-xs text-muted-foreground">{t("instances.order.manualHelp")}</p>
      )}
      {view.visible.length === 0 && <p role="status">{t("instances.noResults")}</p>}
    </div>
  );
}
