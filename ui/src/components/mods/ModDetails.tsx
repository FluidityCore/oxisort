import { ExternalLink, FolderOpen } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { ModDescription } from "@/components/mods/ModDescription";
import { ModNoteEditor } from "@/components/mods/ModNoteEditor";
import type { GithubMod } from "@/bindings";
import { useDescriptionMarkup } from "@/hooks/useDescriptionMarkup";
import { useModPreview } from "@/hooks/useModPreview";
import type { CatalogEntries } from "@/lib/catalog";
import { describeIssue } from "@/lib/messages";
import { missingDependency } from "@/lib/missing";
import { extraFields, formatBytes } from "@/lib/modDetails";
import { sourceLabel } from "@/lib/sourceLabel";
import type {
  CommunityRulesForMod,
  Issue,
  Mod,
  ModNote,
  ModReplacement,
  ModsById,
} from "@/lib/types";

type ModDetailsProps = {
  gameId: string;
  mod: Mod | null;
  mods: ModsById;
  /** Every installed copy when the mod is installed more than once. */
  copies: Mod[] | undefined;
  issues: Issue[] | undefined;
  /** What the community rules say about this mod, if anything. */
  community: CommunityRulesForMod | null;
  /** Bytes on disk of the mod, once known. */
  size: number | undefined;
  /** Opens the folder of the mod with this id in the file manager. */
  onOpenFolder: (id: string) => void;
  /** Opens the web page of the mod with this id in the browser. */
  onOpenUrl: (id: string) => void;
  /** Names of the missing mods the catalog knows. */
  catalog: CatalogEntries;
  /** Opens the Workshop page of the catalog mod with this id. */
  onOpenWorkshop: (id: string) => void;
  /** What "Use This Instead" suggests in place of this mod, if anything. */
  replacement: ModReplacement | undefined;
  /** Opens the page of the replacement suggested for the mod with this id. */
  onOpenReplacement: (id: string) => void;
  /** Where the mod came from when it was installed from a GitHub release. */
  github: GithubMod | undefined;
  /** Opens the dialog to change a GitHub mod to another release. */
  onChangeVersion: (found: GithubMod) => void;
  /** The user's color, tags and comment for this mod, if any. */
  note: ModNote | undefined;
  /** Saves the mod's new note. */
  onNoteChange: (id: string, note: ModNote) => void;
};

export function ModDetails({
  gameId,
  mod,
  mods,
  copies,
  issues,
  community,
  size,
  onOpenFolder,
  onOpenUrl,
  catalog,
  onOpenWorkshop,
  replacement,
  onOpenReplacement,
  github,
  onChangeVersion,
  note,
  onNoteChange,
}: ModDetailsProps) {
  const { t } = useTranslation();
  const preview = useModPreview(gameId, mod);
  const markup = useDescriptionMarkup(gameId);
  if (!mod) {
    return (
      <aside className="w-full min-w-0 p-4 text-sm text-muted-foreground">
        {t("mods.details.empty")}
      </aside>
    );
  }
  return (
    <aside className="flex w-full min-w-0 flex-col gap-3 overflow-y-auto p-4 text-sm">
      {preview && (
        <img
          src={preview}
          alt={t("mods.details.preview", { name: mod.name })}
          data-testid="mod-preview"
          className="max-h-48 w-full rounded-md border object-contain"
        />
      )}
      <Summary mod={mod} size={size} />
      {replacement && (
        <ReplacementNote replacement={replacement} onOpen={() => onOpenReplacement(mod.id.id)} />
      )}
      {github && <GithubSource found={github} onChange={() => onChangeVersion(github)} />}
      <ModNoteEditor
        key={`notes-${mod.id.id}`}
        note={note}
        onChange={(next) => onNoteChange(mod.id.id, next)}
      />
      {mod.summary && (
        <p data-testid="mod-summary" className="text-xs text-muted-foreground">
          {mod.summary}
        </p>
      )}
      {mod.description && markup && (
        <ModDescription key={mod.id.id} text={mod.description} markup={markup} />
      )}
      {mod.url && <WebPage url={mod.url} onOpen={() => onOpenUrl(mod.id.id)} />}
      <Button
        variant="outline"
        size="sm"
        className="self-start"
        onClick={() => onOpenFolder(mod.id.id)}
      >
        <FolderOpen /> {t("mods.details.openFolder")}
      </Button>
      {copies && <Copies copies={copies} />}
      <Separator />
      <Relation
        label={t("mods.details.requires")}
        ids={mod.requires.map((dep) => dep.id)}
        mods={mods}
      />
      <Relation label={t("mods.details.loadsAfter")} ids={mod.load_after} mods={mods} />
      <Relation label={t("mods.details.loadsBefore")} ids={mod.load_before} mods={mods} />
      <Relation
        label={t("mods.details.incompatibleWith")}
        ids={mod.incompatible_with}
        mods={mods}
      />
      {community && <CommunityRules rules={community} mods={mods} />}
      {issues?.map((issue, i) => (
        <div key={i} className="flex flex-col items-start gap-1">
          <p className={issue.severity === "Error" ? "text-destructive" : "text-warning"}>
            {describeIssue(issue, mods, catalog)}
          </p>
          <WorkshopLinks issue={issue} catalog={catalog} onOpen={onOpenWorkshop} />
        </div>
      ))}
    </aside>
  );
}

/** A Workshop button for each mod a missing-dependency issue names that the catalog knows. */
function WorkshopLinks(props: {
  issue: Issue;
  catalog: CatalogEntries;
  onOpen: (id: string) => void;
}) {
  const { t } = useTranslation();
  const { issue, catalog, onOpen } = props;
  if (missingDependency(issue)?.installed !== false) return null;
  return issue.related
    .filter((id) => catalog[id])
    .map((id) => (
      <Button key={id} variant="outline" size="xs" onClick={() => onOpen(id)}>
        <ExternalLink /> {t("mods.details.workshopLink", { name: catalog[id].name })}
      </Button>
    ));
}

function Summary({ mod, size }: { mod: Mod; size: number | undefined }) {
  const { t } = useTranslation();
  return (
    <>
      <header>
        <h2 className="text-base font-semibold">{mod.name}</h2>
        <p className="font-mono text-xs break-all text-muted-foreground">{mod.id.id}</p>
      </header>
      <div className="flex flex-wrap gap-1">
        <Badge variant="secondary">{sourceLabel(mod.source)}</Badge>
        {mod.version && <Badge variant="outline">v{mod.version}</Badge>}
        {mod.supported_versions.map((v) => (
          <Badge key={v} variant="outline">
            {v}
          </Badge>
        ))}
      </div>
      {mod.authors.length > 0 && <p>{t("mods.details.by", { authors: mod.authors.join(", ") })}</p>}
      <p className="text-xs break-all text-muted-foreground">{mod.path}</p>
      <dl className="flex flex-col gap-0.5 text-xs">
        {size !== undefined && <Field label={t("mods.details.size")} value={formatBytes(size)} />}
        {extraFields(mod.extra).map((field) => (
          <Field key={field.label} {...field} />
        ))}
      </dl>
    </>
  );
}

function Field({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex gap-1">
      <dt className="text-muted-foreground">{label}:</dt>
      <dd className="break-all">{value}</dd>
    </div>
  );
}

/** The backend opens the page by mod id; the URL is only shown here. */
function WebPage({ url, onOpen }: { url: string; onOpen: () => void }) {
  return (
    <button
      type="button"
      onClick={onOpen}
      className="self-start text-left text-xs break-all text-primary underline-offset-4 hover:underline focus-visible:underline"
    >
      {url}
    </button>
  );
}

/** The first copy is the one Oxisort uses; the rest are listed so they can be removed. */
function Copies({ copies }: { copies: Mod[] }) {
  const { t } = useTranslation();
  return (
    <div className="rounded-md border border-warning/50 p-2">
      <h3 className="text-xs font-medium text-warning">
        {t("mods.details.installedTimes", { count: copies.length })}
      </h3>
      <ul className="mt-1 flex flex-col gap-1">
        {copies.map((copy, i) => (
          <li key={copy.path} className="text-xs break-all">
            <Badge variant={i === 0 ? "secondary" : "outline"}>
              {i === 0 ? t("mods.details.used") : sourceLabel(copy.source)}
            </Badge>{" "}
            {copy.path}
          </li>
        ))}
      </ul>
    </div>
  );
}

function Relation({ label, ids, mods }: { label: string; ids: string[]; mods: ModsById }) {
  if (ids.length === 0) return null;
  return (
    <div>
      <h3 className="text-xs font-medium text-muted-foreground">{label}</h3>
      <ul>
        {ids.map((id) => (
          <li key={id} className={mods[id] ? "" : "text-muted-foreground italic"}>
            {mods[id]?.name ?? id}
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Extra relations from the community rules database, applied when sorting. */
function CommunityRules({ rules, mods }: { rules: CommunityRulesForMod; mods: ModsById }) {
  const { t } = useTranslation();
  return (
    <section
      aria-label={t("mods.details.communityRules")}
      className="flex flex-col gap-2 rounded-md border p-2"
    >
      <h3 className="text-xs font-medium">{t("mods.details.communityRules")}</h3>
      {rules.tiers.length > 0 && (
        <div className="flex flex-wrap gap-1">
          {rules.tiers.map((tier) => (
            <Badge key={tier} variant="outline">
              {tier}
            </Badge>
          ))}
        </div>
      )}
      <Relation label={t("mods.details.loadsAfter")} ids={rules.load_after} mods={mods} />
      <Relation label={t("mods.details.loadsBefore")} ids={rules.load_before} mods={mods} />
      <Relation
        label={t("mods.details.incompatibleWith")}
        ids={rules.incompatible_with}
        mods={mods}
      />
    </section>
  );
}

/** The backend opens the replacement's page by mod id. */
function ReplacementNote({
  replacement,
  onOpen,
}: {
  replacement: ModReplacement;
  onOpen: () => void;
}) {
  const { t } = useTranslation();
  return (
    <section
      aria-label={t("mods.details.replacement")}
      className="flex flex-col gap-2 rounded-md border border-warning/50 p-2"
    >
      <p className="text-xs font-medium text-warning">
        {t("mods.details.useInstead", { name: replacement.replacement_name })}
      </p>
      {replacement.installed && (
        <p className="text-xs text-muted-foreground">{t("mods.details.alreadyInstalled")}</p>
      )}
      {replacement.has_page && (
        <Button variant="outline" size="sm" className="self-start" onClick={onOpen}>
          <ExternalLink /> {t("mods.details.openPage")}
        </Button>
      )}
    </section>
  );
}

/** Where a mod installed from a GitHub release came from, and a way to change its version. */
function GithubSource({ found, onChange }: { found: GithubMod; onChange: () => void }) {
  const { t } = useTranslation();
  return (
    <section
      aria-label={t("github.details.changeVersion")}
      className="flex flex-col gap-2 rounded-md border p-2"
    >
      <p className="text-xs break-all" data-testid="github-source">
        {t("github.details.from", { repo: found.repo, tag: found.tag })}
      </p>
      <Button variant="outline" size="sm" className="self-start" onClick={onChange}>
        {t("github.details.changeVersion")}
      </Button>
    </section>
  );
}
