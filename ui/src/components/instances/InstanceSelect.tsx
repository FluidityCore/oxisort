import { Check, ChevronDown } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { InstanceDialogs, type InstanceDialog } from "@/components/instances/InstanceDialogs";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Separator } from "@/components/ui/separator";
import { useInstances, type InstancesApi } from "@/hooks/useInstances";

type InstanceSelectProps = {
  /** The key of the open instance. */
  gameId: string;
  /** Opens the instance with this key. */
  onSelect: (key: string) => void;
};

/** Picks the instance of the game to work in, and creates, renames, deletes, backs up and restores them. */
export function InstanceSelect({ gameId, onSelect }: InstanceSelectProps) {
  const { t } = useTranslation();
  const instances = useInstances(gameId, onSelect, true);
  const [dialog, setDialog] = useState<InstanceDialog>(null);
  const ask = (next: InstanceDialog) => {
    instances.clearError();
    setDialog(next);
  };
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="outline" size="sm" aria-label={t("instances.label")}>
            {instances.current?.name ?? t("instances.default")}
            {versionLabel(instances, gameId)} <ChevronDown />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          <InstanceOptions instances={instances} gameId={gameId} onSelect={onSelect} ask={ask} />
        </DropdownMenuContent>
      </DropdownMenu>
      <InstanceDialogs
        gameId={gameId}
        instances={instances}
        open={dialog}
        onClose={() => setDialog(null)}
      />
    </>
  );
}

function InstanceOptions({
  instances,
  gameId,
  onSelect,
  ask,
}: InstanceSelectProps & { instances: InstancesApi; ask: (next: InstanceDialog) => void }) {
  const { t } = useTranslation();
  const { actions, current } = instances;
  const isDefault = current?.is_default ?? true;
  return (
    <>
      {instances.instances.map((instance) => (
        <DropdownMenuItem
          key={instance.key}
          onSelect={() => instance.key !== gameId && onSelect(instance.key)}
        >
          <Check className={instance.key === gameId ? "" : "invisible"} />
          {instance.name}
          {versionLabel(instances, instance.key)}
        </DropdownMenuItem>
      ))}
      <Separator className="my-1" />
      <DropdownMenuItem onSelect={() => ask("new")}>{t("instances.new.menu")}</DropdownMenuItem>
      <DropdownMenuItem onSelect={() => ask("edit")}>{t("instances.edit.menu")}</DropdownMenuItem>
      <DropdownMenuItem disabled={isDefault} onSelect={() => ask("delete")}>
        {t("instances.delete.menu")}
      </DropdownMenuItem>
      <Separator className="my-1" />
      <DropdownMenuItem onSelect={() => void actions.backup()}>
        {t("instances.backup")}
      </DropdownMenuItem>
      <DropdownMenuItem onSelect={() => void actions.restore()}>
        {t("instances.restore")}
      </DropdownMenuItem>
    </>
  );
}

function versionLabel(instances: InstancesApi, key: string): string {
  const version = instances.summaries.find((instance) => instance.key === key)?.game_version;
  return version ? ` · ${version}` : "";
}
