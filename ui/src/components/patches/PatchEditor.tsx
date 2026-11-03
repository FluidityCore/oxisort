import { CircleAlert, CircleCheck, CircleHelp, Save, ShieldCheck } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import type { PatchInfo_Serialize as PatchInfo, PathCheck } from "@/bindings";
import { PatchAssistant } from "@/components/patches/PatchAssistant";
import { PatchStatus } from "@/components/patches/PatchStatus";
import { TargetPicker } from "@/components/patches/TargetPicker";
import { ConfirmAction } from "@/components/settings/ConfirmAction";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Patches } from "@/hooks/usePatches";
import { appendOperation, operationPaths } from "@/lib/patchOperations";
import type { ModsById } from "@/lib/types";

type PatchEditorProps = {
  /** The saved patch being edited, or null for a new one. */
  patch: PatchInfo | null;
  patches: Patches;
  mods: ModsById;
  onSaved: (id: string) => void;
  onDeleted: () => void;
};

type Draft = { title: string; targets: string[]; operations: string };

const EMPTY: Draft = { title: "", targets: [], operations: "" };

/** Loads a saved patch's draft, or starts empty for a new one. */
function useDraft(patches: Patches, id: string | null) {
  const [draft, setDraft] = useState<Draft | null>(id ? null : EMPTY);
  useEffect(() => {
    if (!id) return;
    void patches.read(id).then((saved) => saved && setDraft(saved));
    // Only the patch's id decides what to load; `patches` changes on every refresh.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);
  return [draft, setDraft] as const;
}

/** Edits one patch: its name, the mods it targets and its operations, with checks and review. */
export function PatchEditor({ patch, patches, mods, onSaved, onDeleted }: PatchEditorProps) {
  const { t } = useTranslation();
  const [draft, setDraft] = useDraft(patches, patch?.id ?? null);
  if (!draft) return <p className="text-sm text-muted-foreground">{t("patches.loading")}</p>;
  const change = (patchPart: Partial<Draft>) => setDraft({ ...draft, ...patchPart });
  const save = async () => {
    const id = await patches.save({ id: patch?.id ?? null, ...draft });
    if (id) onSaved(id);
  };
  return (
    <div className="flex max-w-4xl flex-col gap-6">
      <label className="flex flex-col gap-1.5 text-sm">
        {t("patches.name")}
        <Input
          value={draft.title}
          placeholder={t("patches.namePlaceholder")}
          onChange={(event) => change({ title: event.target.value })}
        />
      </label>
      {patch && <PatchStatus patch={patch} onReviewed={() => void patches.review(patch.id)} />}
      <TargetPicker
        mods={mods}
        targets={draft.targets}
        onChange={(targets) => change({ targets })}
      />
      <OperationsField
        draft={draft}
        patches={patches}
        onChange={(operations) => change({ operations })}
      />
      <PatchAssistant
        patches={patches}
        mods={mods}
        targets={draft.targets}
        onAdd={(operation) => change({ operations: appendOperation(draft.operations, operation) })}
      />
      <EditorActions
        patch={patch}
        patches={patches}
        canSave={draft.targets.length > 0}
        onSave={save}
        onDeleted={onDeleted}
      />
    </div>
  );
}

type OperationsFieldProps = {
  draft: Draft;
  patches: Patches;
  onChange: (operations: string) => void;
};

function OperationsField({ draft, patches, onChange }: OperationsFieldProps) {
  const { t } = useTranslation();
  const [checks, setChecks] = useState<{ path: string; check: PathCheck | null }[]>([]);
  const validate = async () => {
    const paths = operationPaths(draft.operations);
    setChecks(
      await Promise.all(
        paths.map(async (path) => ({ path, check: await patches.check(path, draft.targets) })),
      ),
    );
  };
  return (
    <section className="flex flex-col gap-2" aria-labelledby="patch-operations">
      <div className="flex items-center justify-between gap-2">
        <h3 id="patch-operations" className="text-base font-semibold">
          {t("patches.operations")}
        </h3>
        <Button
          size="sm"
          variant="outline"
          disabled={draft.targets.length === 0}
          onClick={() => void validate()}
        >
          <ShieldCheck /> {t("patches.validate")}
        </Button>
      </div>
      <p className="max-w-[65ch] text-sm text-muted-foreground">{t("patches.operationsHelp")}</p>
      <textarea
        aria-labelledby="patch-operations"
        value={draft.operations}
        spellCheck={false}
        onChange={(event) => onChange(event.target.value)}
        className="min-h-56 w-full rounded-lg border border-input bg-transparent p-3 font-mono text-xs outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
      />
      {checks.length > 0 && <CheckResults checks={checks} />}
    </section>
  );
}

function CheckResults({ checks }: { checks: { path: string; check: PathCheck | null }[] }) {
  return (
    <ul className="flex flex-col gap-1 text-xs" data-testid="patch-checks">
      {checks.map(({ path, check }, index) => (
        <li key={`${index}:${path}`} className="flex items-start gap-2">
          <CheckIcon check={check} />
          <code className="min-w-0 flex-1 break-all">{path}</code>
          <CheckLabel check={check} />
        </li>
      ))}
    </ul>
  );
}

function CheckIcon({ check }: { check: PathCheck | null }) {
  if (check?.kind === "Matches")
    return <CircleCheck className="size-4 shrink-0 text-primary" aria-hidden="true" />;
  if (check?.kind === "Unsupported")
    return <CircleHelp className="size-4 shrink-0 text-warning" aria-hidden="true" />;
  return <CircleAlert className="size-4 shrink-0 text-destructive" aria-hidden="true" />;
}

function CheckLabel({ check }: { check: PathCheck | null }) {
  const { t } = useTranslation();
  if (!check) return null;
  const text =
    check.kind === "Matches"
      ? t("patches.check.matches", { count: check.detail })
      : check.kind === "NoMatch"
        ? t("patches.check.noMatch")
        : t(check.kind === "Unsupported" ? "patches.check.unsupported" : "patches.check.invalid", {
            detail: check.detail,
          });
  return <span className="shrink-0 text-muted-foreground">{text}</span>;
}

type EditorActionsProps = {
  patch: PatchInfo | null;
  patches: Patches;
  canSave: boolean;
  onSave: () => Promise<void>;
  onDeleted: () => void;
};

function EditorActions({ patch, patches, canSave, onSave, onDeleted }: EditorActionsProps) {
  const { t } = useTranslation();
  const remove = async () => {
    if (!patch) return;
    await patches.remove(patch.id);
    onDeleted();
  };
  return (
    <div className="flex flex-wrap justify-end gap-2 border-t pt-4">
      {patch && (
        <ConfirmAction
          label={t("patches.delete")}
          title={t("patches.deleteConfirmTitle")}
          body={t("patches.deleteConfirmBody", { title: patch.title })}
          onConfirm={() => void remove()}
        />
      )}
      <Button disabled={!canSave} onClick={() => void onSave()}>
        <Save /> {t("patches.save")}
      </Button>
    </div>
  );
}
