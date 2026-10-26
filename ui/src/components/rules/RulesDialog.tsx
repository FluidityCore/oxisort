import { ArrowDownUp, Undo2 } from "lucide-react";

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
  const { modId, open, setOpen } = editor;
  const sortNow = () => {
    setOpen(false);
    void editor.saved().then(onSort);
  };
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Rules</DialogTitle>
          <DialogDescription>
            Your rules win over the community&apos;s when they disagree. Sort to apply them to the
            load order.
          </DialogDescription>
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
            <ArrowDownUp /> Sort now
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

type ModChoiceProps = { modId: string | null; mods: ModsById; onChoose: (id: string) => void };

function ModChoice({ modId, mods, onChoose }: ModChoiceProps) {
  const chosen = modId === null ? undefined : mods[modId];
  return (
    <section aria-label="Mod" className="flex flex-col gap-2">
      <h3 className="text-xs font-medium">
        {chosen ? `Rules for ${chosen.name}` : "Pick the mod to edit"}
      </h3>
      <ModPicker
        mods={mods}
        exclude={modId === null ? [] : [modId]}
        label={chosen ? "Edit another mod" : "Mod to edit"}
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
  return (
    <section aria-label="Ignored issues" className="flex flex-col gap-2 border-t pt-3">
      <h3 className="text-xs font-medium">Ignored issues ({ignored.length})</h3>
      {ignored.length === 0 && (
        <p className="text-sm text-muted-foreground">No issues are ignored.</p>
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
                aria-label={`Stop ignoring ${kind} of ${name}`}
                onClick={() => void onRestore(entry)}
              >
                <Undo2 /> Stop ignoring
              </Button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
