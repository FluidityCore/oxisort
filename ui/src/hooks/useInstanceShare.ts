import { t } from "i18next";
import { toast } from "sonner";
import { commands, type SharedList } from "@/bindings";
import { useShareLinkActions } from "@/components/toolbar/ListLinkDialogs";
import { describeError } from "@/lib/messages";
import { buildListReport } from "@/lib/modListReport";
import { indexMods, missingActive } from "@/state/modListReducer";

async function shareInstance(
  key: string,
  includeComments?: boolean,
  includePatches = false,
): Promise<SharedList | null> {
  const scan = await commands.scanMods(key);
  if (scan.status === "error") {
    toast.error(describeError(scan.error));
    return null;
  }
  const { mods } = indexMods(scan.data.report.mods);
  const active = scan.data.active?.filter((id) => id in mods) ?? Object.keys(mods);
  const report = buildListReport(active, missingActive(scan.data), mods);
  const result =
    includeComments === undefined
      ? await commands.shareRentryList(report)
      : await commands.shareAnnotatedList(
          key,
          scan.data.active ?? active,
          includeComments,
          includePatches,
        );
  if (result.status === "error") {
    toast.error(describeError(result.error));
    return null;
  }
  try {
    await navigator.clipboard.writeText(result.data.url);
    toast.success(t("instances.share.copied"));
  } catch {
    toast.error(t("app.clipboard.failed"));
  }
  return result.data;
}

/** Scans the requested instance without navigating away from the library. */
export function useInstanceShare() {
  return useShareLinkActions(
    (key: string) => shareInstance(key),
    (comments: boolean, patches: boolean, key: string) => shareInstance(key, comments, patches),
  );
}
