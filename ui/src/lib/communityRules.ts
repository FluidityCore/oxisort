import i18n, { t } from "i18next";

import type { CommunityRules, CommunityRulesForMod } from "@/lib/types";

/** The community rules that mention `id`, or `null` if none do. */
export function rulesForMod(
  community: CommunityRules | null,
  id: string,
): CommunityRulesForMod | null {
  if (!community) return null;
  const relations = community.rules.relations[id];
  const tiers = Object.entries(community.rules.tier_members)
    .filter(([, members]) => members.includes(id))
    .map(([tier]) => tier);
  if (!relations && tiers.length === 0) return null;
  return {
    load_after: relations?.load_after ?? [],
    load_before: relations?.load_before ?? [],
    incompatible_with: relations?.incompatible_with ?? [],
    tiers,
  };
}

/** e.g. "631 mods · updated 23/10/2026". */
export function describeRules(community: CommunityRules | null): string {
  if (!community) return t("rules.community.notDownloaded");
  const date = new Date(community.downloaded_at * 1000).toLocaleDateString(i18n.language);
  return t("rules.community.status", { count: community.total_mods, date });
}
