//! Searching text inside the files of scanned mods (or the game's config
//! folder), in the background. The UI only names mods by id and a folder by
//! kind; every path searched comes from the backend's own scan.

mod jobs;
mod page;
mod roots;
mod walk;

use oxisort_core::SearchLayout;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

pub use jobs::FileSearches;
pub use page::{SearchPage, search_page};
pub use roots::resolve_roots;
pub use walk::{MAX_HITS, Root, search};

use crate::error::CommandError;

/// What to look for and which files to leave out.
#[derive(Debug, Clone, Deserialize, specta::Type)]
pub struct SearchOptions {
    pub query: String,
    pub case_sensitive: bool,
    /// Treat `query` as a regular expression instead of plain text.
    pub regex: bool,
    /// Only the game's data files (see [`SearchLayout::data_extension`]).
    pub data_files_only: bool,
    pub skip_translations: bool,
    pub skip_git: bool,
    pub skip_source: bool,
    pub skip_textures: bool,
}

/// Where to search.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "kind")]
pub enum SearchScope {
    /// The folders of these scanned mods.
    Mods { mod_ids: Vec<String> },
    /// The game's config folder.
    Config,
}

/// A line that matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct SearchHit {
    /// The scanned mod the file belongs to; `None` for the config folder.
    pub mod_id: Option<String>,
    /// Path inside the mod (or config) folder, with `/` separators.
    pub file: String,
    /// 1-based.
    pub line: u32,
    pub preview: String,
}

/// How a search ended.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct SearchSummary {
    pub files: u32,
    pub hits: u32,
    /// The search stopped at the limit of hits.
    pub truncated: bool,
    pub cancelled: bool,
}

/// What a running search sends to the UI.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "kind")]
pub enum SearchEvent {
    Hits { hits: Vec<SearchHit> },
    Done { summary: SearchSummary },
}

/// Which files and folders a search goes into.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    /// Lower case, without the dot.
    pub extension: Option<String>,
    /// Folder names to leave out, at any depth.
    pub skip_dirs: Vec<String>,
}

impl Filters {
    /// The options' choices, with the folder names the game uses. A choice for
    /// something the game doesn't have is ignored.
    pub fn new(options: &SearchOptions, layout: &SearchLayout) -> Self {
        let wanted = [
            (options.skip_translations, layout.translations_folder),
            (options.skip_source, layout.source_folder),
            (options.skip_textures, layout.textures_folder),
            (options.skip_git, Some(".git")),
        ];
        Self {
            extension: layout
                .data_extension
                .filter(|_| options.data_files_only)
                .map(str::to_ascii_lowercase),
            skip_dirs: wanted
                .into_iter()
                .filter_map(|(skip, name)| name.filter(|_| skip))
                .map(str::to_string)
                .collect(),
        }
    }
}

/// The matcher for `options`. Plain text is escaped, so one matcher serves both.
pub fn build_matcher(options: &SearchOptions) -> Result<Regex, CommandError> {
    if options.query.is_empty() {
        return Err(CommandError::Unavailable("Nothing to search for".into()));
    }
    let pattern = if options.regex {
        options.query.clone()
    } else {
        regex::escape(&options.query)
    };
    RegexBuilder::new(&pattern)
        .case_insensitive(!options.case_sensitive)
        .build()
        .map_err(|error| CommandError::Unavailable(format!("Invalid regular expression: {error}")))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn options(query: &str) -> SearchOptions {
        SearchOptions {
            query: query.into(),
            case_sensitive: false,
            regex: false,
            data_files_only: false,
            skip_translations: false,
            skip_git: false,
            skip_source: false,
            skip_textures: false,
        }
    }

    #[test]
    fn plain_text_is_matched_literally_and_ignoring_case() {
        let matcher = build_matcher(&options("a.b(c")).expect("matcher");
        assert!(matcher.is_match("x A.B(C y"));
        assert!(!matcher.is_match("aXb(c"));
    }

    #[test]
    fn case_sensitive_search_respects_case() {
        let mut sensitive = options("Harmony");
        sensitive.case_sensitive = true;
        let matcher = build_matcher(&sensitive).expect("matcher");
        assert!(matcher.is_match("Harmony"));
        assert!(!matcher.is_match("harmony"));
    }

    #[test]
    fn regex_search_uses_the_pattern() {
        let mut pattern = options(r"<li>\w+\.mod</li>");
        pattern.regex = true;
        let matcher = build_matcher(&pattern).expect("matcher");
        assert!(matcher.is_match("<li>a.mod</li>"));
    }

    #[test]
    fn an_invalid_regex_or_an_empty_query_is_refused() {
        let mut broken = options("(");
        broken.regex = true;
        assert!(matches!(
            build_matcher(&broken),
            Err(CommandError::Unavailable(_))
        ));
        assert!(matches!(
            build_matcher(&options("")),
            Err(CommandError::Unavailable(_))
        ));
    }

    #[test]
    fn filters_use_the_games_folder_names_and_ignore_what_it_lacks() {
        let layout = SearchLayout {
            data_extension: Some("XML"),
            translations_folder: Some("Languages"),
            source_folder: None,
            textures_folder: Some("Textures"),
        };
        let mut all = options("x");
        all.data_files_only = true;
        all.skip_translations = true;
        all.skip_git = true;
        all.skip_source = true;
        all.skip_textures = true;
        let filters = Filters::new(&all, &layout);
        assert_eq!(filters.extension.as_deref(), Some("xml"));
        assert_eq!(filters.skip_dirs, ["Languages", "Textures", ".git"]);
        assert_eq!(Filters::new(&options("x"), &layout), Filters::default());
    }
}
