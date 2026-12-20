import { CircleAlert, CircleCheck, LoaderCircle } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import { commands, type DisabledMod, type Mod, type ProbeReport } from "@/bindings";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { describeError } from "@/lib/messages";

/** Where the game runs for the test: a private throwaway folder, or the game's own folders. */
export type ListTestFolder = "private" | "game";

type ListTestDialogProps = {
  gameId: string;
  folder: ListTestFolder;
  /** The active list, in load order. */
  active: string[];
  /** Installed mods, to name the ones the log blames. */
  mods: Mod[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

type Tested = { status: "running" } | { status: "error"; message: string } | ProbeReport;

/**
 * Starts the game with the active list (in a separate folder, if the game has one) until every
 * mod has loaded, then shows which mods' code failed. Mount it only while open: it tests once,
 * when it mounts.
 */
export function ListTestDialog({
  gameId,
  folder,
  active,
  mods,
  open,
  onOpenChange,
}: ListTestDialogProps) {
  const { t } = useTranslation();
  const tested = useListTest(gameId, active);
  const nameOf = (id: string) =>
    id.startsWith("label:") ? id.slice(6) : (mods.find((found) => found.id.id === id)?.name ?? id);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("integrity.listTest.title")}</DialogTitle>
          <DialogDescription>
            {t(
              folder === "private"
                ? "integrity.listTest.description"
                : "integrity.listTest.descriptionShared",
            )}
          </DialogDescription>
        </DialogHeader>
        {"status" in tested ? (
          <Pending tested={tested} />
        ) : (
          <Report report={tested} nameOf={nameOf} />
        )}
      </DialogContent>
    </Dialog>
  );
}

function useListTest(gameId: string, active: string[]): Tested {
  const [tested, setTested] = useState<Tested>({ status: "running" });
  // The list as it was when the dialog opened: one test, however often the parent renders.
  const [ids] = useState(active);
  useEffect(() => {
    let current = true;
    void commands.testModList(gameId, ids).then((result) => {
      if (!current) return;
      setTested(
        result.status === "ok"
          ? result.data
          : { status: "error", message: describeError(result.error) },
      );
    });
    return () => {
      current = false;
    };
  }, [gameId, ids]);
  return tested;
}

function Pending({ tested }: { tested: Exclude<Tested, ProbeReport> }) {
  const { t } = useTranslation();
  return tested.status === "running" ? (
    <p className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
      <LoaderCircle className="size-4 animate-spin" />
      {t("integrity.listTest.running")}
    </p>
  ) : (
    <p className="py-4 text-sm text-destructive">{tested.message}</p>
  );
}

/** A titled list of the mods `ids`, or nothing when there are none. */
function ModNames({
  title,
  testId,
  ids,
  nameOf,
}: {
  title: string;
  testId: string;
  ids: string[];
  nameOf: (id: string) => string;
}) {
  if (ids.length === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <p className="font-medium">{title}</p>
      <ul className="flex max-h-40 flex-col gap-1 overflow-y-auto" data-testid={testId}>
        {ids.map((id) => (
          <li key={id} data-mod={id}>
            {nameOf(id)}
          </li>
        ))}
      </ul>
    </div>
  );
}

function Report({ report, nameOf }: { report: ProbeReport; nameOf: (id: string) => string }) {
  const { t } = useTranslation();
  const loaded = report.outcome === "loaded";
  const clean = [
    report.not_loaded,
    report.disabled,
    report.limited,
    report.not_approved,
    report.skipped,
  ].every((mods) => mods.length === 0);
  const Icon = loaded && clean ? CircleCheck : CircleAlert;
  const outcome = {
    loaded: t("integrity.listTest.loaded", { seconds: report.seconds }),
    closed: t("integrity.listTest.closed"),
    crashed: t("integrity.listTest.crashed"),
    blocked: t("integrity.listTest.blocked", { title: report.dialog ?? "" }),
    timed_out: t("integrity.listTest.timedOut"),
  }[report.outcome];
  return (
    <div
      className="flex flex-col gap-3 text-sm"
      data-testid="list-test"
      data-outcome={report.outcome}
    >
      <p className={`flex items-center gap-2 ${loaded ? "" : "text-destructive"}`}>
        <Icon className="size-4" />
        {outcome}
      </p>
      <ModNames
        title={t("integrity.listTest.notLoaded", { count: report.not_loaded.length })}
        testId="list-test-missing"
        ids={report.not_loaded}
        nameOf={nameOf}
      />
      <ModNames
        title={t("integrity.listTest.notApproved", { count: report.not_approved.length })}
        testId="list-test-unapproved"
        ids={report.not_approved}
        nameOf={nameOf}
      />
      <ModNames
        title={t("integrity.listTest.skipped", { count: report.skipped.length })}
        testId="list-test-skipped"
        ids={report.skipped}
        nameOf={nameOf}
      />
      <TurnedOff
        title={t("integrity.listTest.disabled", { count: report.disabled.length })}
        testId="list-test-disabled"
        mods={report.disabled}
        nameOf={nameOf}
      />
      <TurnedOff
        title={t("integrity.listTest.limited", { count: report.limited.length })}
        testId="list-test-limited"
        mods={report.limited}
        nameOf={nameOf}
      />
      {report.mods_with_errors.length === 0 ? (
        <p className="text-muted-foreground">{t("integrity.listTest.noErrors")}</p>
      ) : (
        <div className="flex flex-col gap-1">
          <p className="font-medium">{t("integrity.listTest.modsTitle")}</p>
          <ul className="flex flex-col gap-1" data-testid="list-test-mods">
            {report.mods_with_errors.map((found) => (
              <li key={found.id} data-mod={found.id}>
                {nameOf(found.id)} ({found.errors})
              </li>
            ))}
          </ul>
        </div>
      )}
      {report.errors.length > 0 && (
        <ul className="max-h-60 divide-y overflow-y-auto">
          {report.errors.map((error) => (
            <li key={error.text} className="break-all py-1 font-mono text-xs">
              {error.count > 1 ? `${error.count}× ` : ""}
              {error.text}
            </li>
          ))}
        </ul>
      )}
      <p className="text-xs text-muted-foreground">
        {t("integrity.listTest.scope")} <LogPlace report={report} />
      </p>
    </div>
  );
}

/** Where the game's log of the test is: its throwaway folder, or the log file itself. */
function LogPlace({ report }: { report: ProbeReport }) {
  const { t } = useTranslation();
  if (report.folder) return t("integrity.listTest.folder", { folder: report.folder });
  return report.log ? t("integrity.listTest.log", { log: report.log }) : null;
}

interface TurnedOffProps {
  title: string;
  testId: string;
  mods: DisabledMod[];
  nameOf: (id: string) => string;
}

function TurnedOff({ title, testId, mods, nameOf }: TurnedOffProps) {
  if (mods.length === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <p className="font-medium">{title}</p>
      <ul className="flex max-h-40 flex-col gap-1 overflow-y-auto" data-testid={testId}>
        {mods.map((found) => (
          <li key={`${found.tag}\n${found.text}`} data-mod={found.id ?? `label:${found.tag}`}>
            {found.id ? nameOf(found.id) : found.tag}
            <span className="block break-all font-mono text-xs text-muted-foreground">
              {found.text}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}
