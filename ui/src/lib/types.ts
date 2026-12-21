import type {
  CommandError,
  CommunityRules,
  Divider_Serialize,
  DuplicateRule,
  ExtraRelations,
  FolderStats_Serialize,
  GamePaths_Serialize,
  IgnoredIssue,
  Issue,
  ListNotes_Serialize,
  Mod_Serialize,
  ModNote_Serialize,
  ModReplacement,
  ModUpdate,
  DatabaseInfo,
  RenamedMod,
  RuleSet,
  ScanIssue,
  ScanResult_Serialize,
  Snapshot_Serialize,
  UserRules_Serialize,
} from "@/bindings";

// Values coming from the backend use the generated `*_Serialize` shapes.
export type Mod = Mod_Serialize;
export type GamePaths = GamePaths_Serialize;
export type ScanResult = ScanResult_Serialize;
export type Snapshot = Snapshot_Serialize;
export type UserRules = UserRules_Serialize;
/** A note per user rule: by mod id, then by rule key (see `ruleKey`). */
export type RuleComments = UserRules_Serialize["comments"];
export type FolderStats = FolderStats_Serialize;
export type Divider = Divider_Serialize;
export type ModNote = ModNote_Serialize;
export type ListNotes = ListNotes_Serialize;
export type {
  CommandError,
  CommunityRules,
  DuplicateRule,
  ExtraRelations,
  IgnoredIssue,
  Issue,
  ModReplacement,
  ModUpdate,
  DatabaseInfo,
  RenamedMod,
  RuleSet,
  ScanIssue,
};

/** Mods by id, as scanned. */
export type ModsById = Record<string, Mod>;

/** What the user noted about each mod; mods without a note are absent. */
export type NotesById = Record<string, ModNote>;

/** Validator issues grouped by the mod they belong to. */
export type IssuesById = Record<string, Issue[]>;

/** What community rules say about one mod. */
export type CommunityRulesForMod = ExtraRelations & { tiers: string[] };
