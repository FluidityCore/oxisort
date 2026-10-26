import { ArrowDownUp, Undo2 } from "lucide-react";
import { useTranslation } from "react-i18next";

import { ModPicker } from "@/components/rules/ModPicker";
import { ModRulesEditor } from "@/components/rules/ModRulesEditor";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { UserRulesEditor } from "@/hooks/useUserRules";
import { rulesForMod } from "@/lib/communityRules";
import { describeIgnoredKind } from "@/lib/userRules";
import type { CommunityRules, IgnoredIssue, ModsById } from "@/lib/types";

type RulesDialogProps = {
  editor: UserRulesEditor;
  mods: ModsById;
  community: CommunityRules | null;
  /** Sorts the active list, so the rules take effect. */
  onSort: () => void;
};

/** Edits the user's load-order rules per mod, and lists the ignored issues. */
export function RulesDialog({ editor, mods, community, onSort }: RulesDialogProps) {
  const { t } = useTranslation();
  const { modId, open, setOpen } = editor;
  const sortNow = () => {
    setOpen(false);
    void editor.saved().then(onSort);
  };
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("rules.dialog.title")}</DialogTitle>
          <DialogDescription>{t("rules.dialog.description")}</DialogDescription>
        </DialogHeader>
        <ModChoice modId={modId} mods={mods} onChoose={(id) => editor.show(id)} />
        {modId !== null && mods[modId] && (
          <ModRulesEditor
            key={modId}
            modId={modId}
            mods={mods}
            rules={editor.rules}
            tiers={editor.tiers}
            community={rulesForMod(community, modId)}
            onChange={(rules) => void editor.saveRules(rules)}
          />
        )}
        <IgnoredSection ignored={editor.ignored} mods={mods} onRestore={editor.unignore} />
        <DialogFooter>
          <Button onClick={sortNow}>
            <ArrowDownUp /> {t("rules.dialog.sortNow")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

type ModChoiceProps = { modId: string | null; mods: ModsById; onChoose: (id: string) => void };

function ModChoice({ modId, mods, onChoose }: ModChoiceProps) {
  const { t } = useTranslation();
  const chosen = modId === null ? undefined : mods[modId];
  return (
    <section aria-label={t("rules.modChoice.label")} className="flex flex-col gap-2">
      <h3 className="text-xs font-medium">
        {chosen ? t("rules.modChoice.rulesFor", { name: chosen.name }) : t("rules.modChoice.pick")}
      </h3>
      <ModPicker
        mods={mods}
        exclude={modId === null ? [] : [modId]}
        label={chosen ? t("rules.modChoice.editAnother") : t("rules.modChoice.modToEdit")}
        onPick={onChoose}
      />
    </section>
  );
}

type IgnoredSectionProps = {
  ignored: IgnoredIssue[];
  mods: ModsById;
  onRestore: (entry: IgnoredIssue) => Promise<void>;
};

function IgnoredSection({ ignored, mods, onRestore }: IgnoredSectionProps) {
  const { t } = useTranslation();
  return (
    <section aria-label={t("rules.ignored.label")} className="flex flex-col gap-2 border-t pt-3">
      <h3 className="text-xs font-medium">{t("rules.ignored.title", { count: ignored.length })}</h3>
      {ignored.length === 0 && (
        <p className="text-sm text-muted-foreground">{t("rules.ignored.none")}</p>
      )}
      <ul className="divide-y" data-testid="ignored-list">
        {ignored.map((entry) => {
          const name = mods[entry.mod_id]?.name ?? entry.mod_id;
          const kind = describeIgnoredKind(entry.kind);
          return (
            <li key={`${entry.mod_id}/${entry.kind}`} className="flex items-center gap-2 py-1">
              <span className="min-w-0 flex-1 truncate text-sm">
                {name} <span className="text-muted-foreground">· {kind}</span>
              </span>
              <Button
                variant="outline"
                size="sm"
                aria-label={t("rules.ignored.stopLabel", { kind, name })}
                onClick={() => void onRestore(entry)}
              >
                <Undo2 /> {t("rules.ignored.stop")}
              </Button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
