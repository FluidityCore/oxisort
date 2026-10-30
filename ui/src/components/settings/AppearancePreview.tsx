import {
  ArrowDownUp,
  CheckSquare,
  GripVertical,
  Play,
  Save,
  Search,
  Square,
  TriangleAlert,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";

/**
 * Lifeless samples drawn with the app's own components (a mod list, buttons, text, a notice and
 * an instance card), so every appearance choice shows here as soon as it's picked.
 */
export function AppearancePreview() {
  return (
    <div
      aria-hidden="true"
      inert
      data-testid="appearance-preview"
      className="grid gap-4 @3xl:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_minmax(0,1fr)]"
    >
      <ModListSample />
      <ControlsSample />
      <TextSample />
    </div>
  );
}

type SampleMod = { name: string; author: string; active: boolean; badge?: "update" | "missing" };

const MODS: SampleMod[] = [
  { name: "Harmony", author: "pardeike", active: true },
  { name: "HugsLib", author: "UnlimitedHugs", active: true, badge: "update" },
  { name: "Combat Extended", author: "CETeam", active: true, badge: "missing" },
  { name: "Vanilla Expanded", author: "Oskar Potocki", active: false },
];

function ModListSample() {
  const { t } = useTranslation();
  return (
    <div className="overflow-hidden rounded-lg border bg-background">
      <div className="flex items-center gap-2 border-b px-3 py-2 text-sm text-muted-foreground">
        <Search className="size-4" /> {t("mods.listPanel.search")}
      </div>
      {MODS.map((mod, index) => (
        <ModRow key={mod.name} mod={mod} selected={index === 0} />
      ))}
    </div>
  );
}

function ModRow({ mod, selected }: { mod: SampleMod; selected: boolean }) {
  const { t } = useTranslation();
  const Box = mod.active ? CheckSquare : Square;
  return (
    <div
      className={`flex items-center gap-2 border-t px-3 py-2 text-sm first:border-t-0 ${selected ? "bg-primary/10" : ""} ${mod.active ? "" : "text-muted-foreground"}`}
    >
      <GripVertical className="size-4 shrink-0 text-muted-foreground" />
      <Box className={`size-4 shrink-0 ${mod.active ? "text-primary" : ""}`} />
      <span className="truncate font-medium">{mod.name}</span>
      <span className="truncate text-xs text-muted-foreground">{mod.author}</span>
      {mod.badge === "update" && (
        <Badge className="ml-auto">{t("appearance.preview.update")}</Badge>
      )}
      {mod.badge === "missing" && (
        <Badge variant="destructive" className="ml-auto">
          {t("rules.kind.missingDependency")}
        </Badge>
      )}
    </div>
  );
}

function ControlsSample() {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap gap-2">
        <Button size="sm">
          <Play /> {t("toolbar.play")}
        </Button>
        <Button size="sm" variant="outline">
          <ArrowDownUp /> {t("toolbar.sort")}
        </Button>
        <Button size="sm" variant="secondary">
          <Save /> {t("common.save")}
        </Button>
        <Button size="sm" variant="destructive">
          {t("instances.delete.menu")}
        </Button>
      </div>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked /> {t("app.workspace.active")}
      </label>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={false} /> {t("app.workspace.inactive")}
      </label>
      <InstanceSample />
    </div>
  );
}

function InstanceSample() {
  const { t } = useTranslation();
  return (
    <div className="overflow-hidden rounded-xl border bg-card">
      <div className="h-12 bg-gradient-to-r from-primary/60 via-primary/30 to-transparent" />
      <div className="flex items-center justify-between gap-2 p-3">
        <span className="text-sm font-semibold">{t("instances.default")}</span>
        <Button size="sm">{t("app.library.open")}</Button>
      </div>
    </div>
  );
}

function TextSample() {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-2">
      <p className="text-lg font-semibold">RimWorld · Tech 1.7</p>
      <p className="text-sm">{t("appearance.preview.text")}</p>
      <p className="text-sm text-muted-foreground">{t("appearance.preview.muted")}</p>
      <p className="text-sm text-primary underline underline-offset-4">rentry.co/oxisort</p>
      <p className="flex gap-2 rounded-md border border-warning/40 bg-warning/10 p-3 text-xs">
        <TriangleAlert className="size-4 shrink-0 text-warning" />
        {t("appearance.preview.warning")}
      </p>
      <div className="flex flex-wrap gap-1.5">
        <Badge>{t("app.workspace.active")}</Badge>
        <Badge variant="secondary">v1.7</Badge>
        <Badge variant="outline">Steam</Badge>
      </div>
    </div>
  );
}
