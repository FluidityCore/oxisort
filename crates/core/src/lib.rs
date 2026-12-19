//! Game-agnostic domain for Oxisort.
//!
//! Nothing game-specific belongs here: no packageIds, XML or Steam paths.

mod adapter;
pub mod bench;
mod conflicts;
mod dependencies;
mod graph;
mod ids;
mod markup;
mod model;
mod patches;
mod rules;
mod sort;
mod summary;
mod validate;

#[cfg(test)]
mod test_support;

pub use adapter::{
    AdapterError, CatalogMod, ConfigReset, CrashFiles, FileFilter, GameAdapter, GamePaths,
    InstanceData, KnownIssue, ListProbe, LocalServer, LogPrompt, LogRules, LongPlay, ModRoot,
    OfficialContent, OptionsFormat, ProbeLog, ProbeMod, ProbeModSettings, ProbeOptions, ProbeReady,
    ProbeStep, ProbeWindows, RemoteVersion, Replacement, SaveFolders, ScanIssue, ScanIssueKind,
    ScanReport, SearchLayout, WorldProbe, WorldRound,
};
pub use conflicts::{FileConflict, file_conflicts};
pub use dependencies::inactive_dependencies;
pub use ids::{GameId, ModId};
pub use model::{Dependency, Mod};
pub use patches::{DefEntry, PatchFormat, PatchModMeta, PatchSource, PathCheck};
pub use rules::{ExtraRelations, RuleSet};
pub use sort::{Pull, SortError, SortRules, Tier, sort};
pub use summary::summarize;
pub use validate::{Issue, IssueKind, Severity, validate, validate_with_versions};
