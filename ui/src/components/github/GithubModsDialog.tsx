import { LoaderCircle } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import type { GithubMod } from "@/bindings";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { GithubMods } from "@/hooks/useGithubMods";

/** The mods installed from GitHub releases: their versions, updates and auto-update. */
export function GithubModsDialog({ github }: { github: GithubMods }) {
  const { t } = useTranslation();
  const [selected, setSelected] = useState<string[]>([]);
  const toggle = (id: string, on: boolean) =>
    setSelected((now) => (on ? [...now, id] : now.filter((other) => other !== id)));
  const ids = selected.filter((id) => id in github.byId);
  return (
    <Dialog open={github.panelOpen} onOpenChange={github.setPanelOpen}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("github.panel.title")}</DialogTitle>
          <DialogDescription>{t("github.panel.description")}</DialogDescription>
        </DialogHeader>
        {github.mods.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t("github.panel.empty")}</p>
        ) : (
          <ul className="flex max-h-80 flex-col gap-2 overflow-y-auto" data-testid="github-mods">
            {github.mods.map((found) => (
              <GithubModRow
                key={found.mod_id}
                found={found}
                newer={github.newer[found.mod_id]}
                checked={ids.includes(found.mod_id)}
                onChecked={(on) => toggle(found.mod_id, on)}
                onAutoUpdate={(on) => void github.setAutoUpdate(found.mod_id, on)}
              />
            ))}
          </ul>
        )}
        <DialogFooter className="flex-wrap">
          <Button
            variant="outline"
            disabled={github.busy || github.mods.length === 0}
            onClick={() => void github.check().then((tags) => setSelected(Object.keys(tags)))}
          >
            {github.busy && <LoaderCircle className="animate-spin" />}
            {t("github.panel.check")}
          </Button>
          <Button
            disabled={github.busy || ids.length === 0}
            onClick={() => void github.update(ids).then(() => setSelected([]))}
          >
            {t("github.panel.updateSelected", { count: ids.length })}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

type RowProps = {
  found: GithubMod;
  /** Tag of the newer release, once the check found one. */
  newer: string | undefined;
  checked: boolean;
  onChecked: (on: boolean) => void;
  onAutoUpdate: (on: boolean) => void;
};

function GithubModRow({ found, newer, checked, onChecked, onAutoUpdate }: RowProps) {
  const { t } = useTranslation();
  return (
    <li
      className="flex items-center gap-3 text-sm"
      data-testid="github-mod"
      data-mod-id={found.mod_id}
    >
      <Checkbox
        checked={checked}
        aria-label={t("github.panel.selectMod", { name: found.name })}
        onCheckedChange={(on) => onChecked(on === true)}
      />
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{found.name}</p>
        <p className="truncate text-xs text-muted-foreground">{found.repo}</p>
      </div>
      <Badge variant="outline">{found.tag}</Badge>
      {newer && <Badge>{t("github.panel.newer", { tag: newer })}</Badge>}
      <label className="flex items-center gap-1.5 text-xs">
        <Checkbox
          checked={found.auto_update}
          aria-label={`${t("github.panel.autoUpdate")} ${found.name}`}
          onCheckedChange={(on) => onAutoUpdate(on === true)}
        />
        {t("github.panel.autoUpdate")}
      </label>
    </li>
  );
}
