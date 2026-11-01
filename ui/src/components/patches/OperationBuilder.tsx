import { Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import type { ChosenNode } from "@/components/patches/DefTree";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { buildOperation, OPERATION_KINDS, type OperationKind } from "@/lib/patchOperations";

/** Chooses what to do with the chosen node and appends the operation to the patch. */
export function OperationBuilder({
  node,
  onAdd,
}: {
  node: ChosenNode;
  onAdd: (operation: string) => void;
}) {
  const { t } = useTranslation();
  const [kind, setKind] = useState<OperationKind>("replace");
  const [value, setValue] = useState(node.xml);
  const [attribute, setAttribute] = useState("");
  const add = () => onAdd(buildOperation(kind, node.path, value, attribute));
  return (
    <div
      className="flex flex-col gap-3 rounded-lg border p-3"
      data-testid="patch-operation-builder"
    >
      <p className="text-sm">
        {t("patches.chosenPath")} <code className="break-all text-xs">{node.path}</code>
      </p>
      <Select value={kind} onValueChange={(next) => setKind(next as OperationKind)}>
        <SelectTrigger aria-label={t("patches.operationKind")} className="w-full max-w-sm">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {OPERATION_KINDS.map((option) => (
            <SelectItem key={option} value={option}>
              {t(`patches.kinds.${option}`)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <p className="max-w-[65ch] text-sm text-muted-foreground">{t(`patches.kindHelp.${kind}`)}</p>
      {kind === "attributeSet" && (
        <label className="flex flex-col gap-1.5 text-sm">
          {t("patches.attribute")}
          <Input
            value={attribute}
            onChange={(event) => setAttribute(event.target.value)}
            className="max-w-sm"
          />
        </label>
      )}
      {kind !== "remove" && (
        <label className="flex flex-col gap-1.5 text-sm">
          {t("patches.value")}
          <textarea
            value={value}
            spellCheck={false}
            onChange={(event) => setValue(event.target.value)}
            className="min-h-24 w-full rounded-lg border border-input bg-transparent p-2 font-mono text-xs outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
          />
        </label>
      )}
      <div>
        <Button size="sm" onClick={add}>
          <Plus /> {t("patches.addOperation")}
        </Button>
      </div>
    </div>
  );
}
