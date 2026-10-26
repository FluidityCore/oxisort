import type {
  CommandError,
  CommunityRules,
  ExtraRelations,
  FolderStats_Serialize,
  GamePaths_Serialize,
  Issue,
  Mod_Serialize,
  ModReplacement,
  ModUpdate,
  ReplacementsInfo,
  ScanIssue,
  ScanResult_Serialize,
  Snapshot_Serialize,
} from "@/bindings";

// Values coming from the backend use the generated `*_Serialize` shapes.
export type Mod = Mod_Serialize;
export type GamePaths = GamePaths_Serialize;
export type ScanResult = ScanResult_Serialize;
export type Snapshot = Snapshot_Serialize;
export type FolderStats = FolderStats_Serialize;
export type {
  CommandError,
  CommunityRules,
  ExtraRelations,
  Issue,
  ModReplacement,
  ModUpdate,
  ReplacementsInfo,
  ScanIssue,
};

/** Mods by id, as scanned. */
export type ModsById = Record<string, Mod>;

/** Validator issues grouped by the mod they belong to. */
export type IssuesById = Record<string, Issue[]>;

/** What community rules say about one mod. */
export type CommunityRulesForMod = ExtraRelations & { tiers: string[] };
