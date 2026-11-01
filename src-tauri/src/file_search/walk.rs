//! The search itself: walks folders and reports the lines that match. Pure
//! over the file system: it takes folders, a matcher and filters, and hands the
//! hits to a callback in batches.
// Adapted from RimSort app/utils/file_search.py (GPL-3.0)

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use regex::Regex;

use super::{Filters, SearchHit, SearchSummary};

/// The search stops after this many hits; the UI says so.
pub const MAX_HITS: u32 = 5000;
/// Bigger files are left out: they are data dumps, not something to read.
const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;
/// A file with a NUL byte this early is binary.
const BINARY_SNIFF_BYTES: usize = 8192;
/// Hits are sent in groups of this size, or sooner if the search is slow.
const BATCH_HITS: usize = 100;
const BATCH_INTERVAL: Duration = Duration::from_millis(150);
const PREVIEW_CHARS: usize = 200;
/// How much of the line before the match a long preview keeps.
const PREVIEW_LEAD_CHARS: usize = 40;

/// A folder to search and what its files belong to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    /// The scanned mod; `None` for the config folder.
    pub mod_id: Option<String>,
    pub folder: PathBuf,
}

/// Searches `roots` in order. `emit` gets each batch of hits and returns
/// whether to go on. The search ends early when `cancel` is set, when `emit`
/// says stop, or at [`MAX_HITS`].
pub fn search(
    roots: &[Root],
    matcher: &Regex,
    filters: &Filters,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(Vec<SearchHit>) -> bool,
) -> SearchSummary {
    let mut run = Run {
        matcher,
        filters,
        cancel,
        emit,
        pending: Vec::new(),
        summary: SearchSummary::default(),
        stopped: false,
        last_flush: Instant::now(),
    };
    for root in roots {
        run.walk(root, &root.folder);
    }
    run.flush();
    run.summary
}

struct Run<'a> {
    matcher: &'a Regex,
    filters: &'a Filters,
    cancel: &'a AtomicBool,
    emit: &'a mut dyn FnMut(Vec<SearchHit>) -> bool,
    pending: Vec<SearchHit>,
    summary: SearchSummary,
    stopped: bool,
    last_flush: Instant,
}

impl Run<'_> {
    /// Whether the search must end now, noting a cancellation.
    fn should_stop(&mut self) -> bool {
        if !self.stopped && self.cancel.load(Ordering::SeqCst) {
            self.summary.cancelled = true;
            self.stopped = true;
        }
        self.stopped
    }

    fn walk(&mut self, root: &Root, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            if self.should_stop() {
                return;
            }
            // Not following links: a mod can't point the search outside its folder.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                if !self.skips_dir(&entry.file_name().to_string_lossy()) {
                    self.walk(root, &path);
                }
            } else if kind.is_file() {
                self.visit_file(root, &path);
            }
        }
    }

    fn skips_dir(&self, name: &str) -> bool {
        self.filters
            .skip_dirs
            .iter()
            .any(|skipped| skipped.eq_ignore_ascii_case(name))
    }

    fn wanted_extension(&self, path: &Path) -> bool {
        let Some(wanted) = &self.filters.extension else {
            return true;
        };
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(wanted))
    }

    fn visit_file(&mut self, root: &Root, path: &Path) {
        if !self.wanted_extension(path) {
            return;
        }
        let Some(text) = read_text(path) else {
            return;
        };
        self.summary.files += 1;
        let file = relative(&root.folder, path);
        for (index, line) in text.lines().enumerate() {
            if !self.matcher.is_match(line) {
                continue;
            }
            let line_number = u32::try_from(index + 1).unwrap_or(u32::MAX);
            self.add_hit(root, &file, line_number, line);
            if self.stopped {
                return;
            }
        }
        self.flush_if_due();
    }

    fn add_hit(&mut self, root: &Root, file: &str, line_number: u32, line: &str) {
        self.pending.push(SearchHit {
            mod_id: root.mod_id.clone(),
            file: file.to_string(),
            line: line_number,
            preview: preview(line, self.matcher),
        });
        self.summary.hits += 1;
        if self.summary.hits >= MAX_HITS {
            self.summary.truncated = true;
            self.stopped = true;
        } else if self.pending.len() >= BATCH_HITS {
            self.flush();
        }
    }

    fn flush_if_due(&mut self) {
        if !self.pending.is_empty() && self.last_flush.elapsed() >= BATCH_INTERVAL {
            self.flush();
        }
    }

    fn flush(&mut self) {
        self.last_flush = Instant::now();
        if self.pending.is_empty() {
            return;
        }
        let batch = std::mem::take(&mut self.pending);
        if !(self.emit)(batch) {
            // Nobody is listening any more.
            self.summary.cancelled = true;
            self.stopped = true;
        }
        self.should_stop();
    }
}

/// The file's text, or `None` when it is too big, binary or unreadable.
fn read_text(path: &Path) -> Option<String> {
    if fs::metadata(path).ok()?.len() > MAX_FILE_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let sniffed = &bytes[..bytes.len().min(BINARY_SNIFF_BYTES)];
    if sniffed.contains(&0) {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    Some(text.trim_start_matches('\u{feff}').to_string())
}

/// `path` inside `root`, with `/` separators on every platform.
fn relative(root: &Path, path: &Path) -> String {
    let inside = path.strip_prefix(root).unwrap_or(path);
    inside
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// The line without its indentation, cut around the match if it is very long.
fn preview(line: &str, matcher: &Regex) -> String {
    let line = line.trim();
    if line.chars().count() <= PREVIEW_CHARS {
        return line.to_string();
    }
    let start = matcher.find(line).map_or(0, |found| found.start());
    let skip = line[..start]
        .chars()
        .count()
        .saturating_sub(PREVIEW_LEAD_CHARS);
    let shown: String = line.chars().skip(skip).take(PREVIEW_CHARS).collect();
    let before = if skip > 0 { "…" } else { "" };
    let after = if skip + PREVIEW_CHARS < line.chars().count() {
        "…"
    } else {
        ""
    };
    format!("{before}{shown}{after}")
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;

    use super::*;
    use crate::file_search::build_matcher;
    use crate::file_search::tests::options;

    /// A folder tree under the temp dir, removed on drop.
    struct Tree(PathBuf);

    impl Tree {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT.fetch_add(1, Ordering::SeqCst);
            let dir =
                std::env::temp_dir().join(format!("oxisort-search-{}-{id}", std::process::id()));
            fs::create_dir_all(&dir).expect("tree");
            Self(dir)
        }

        fn write(&self, file: &str, content: impl AsRef<[u8]>) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
            fs::write(path, content).expect("file");
        }

        fn root(&self) -> Root {
            Root {
                mod_id: Some("mod.a".into()),
                folder: self.0.clone(),
            }
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A mod with the kinds of files a search treats differently.
    fn mod_tree() -> Tree {
        let tree = Tree::new();
        tree.write("About/About.xml", "<name>Gun</name>\r\n<author>x</author>");
        tree.write(
            "Defs/Things.xml",
            "<defs>\n  <label>Big GUN</label>\n</defs>",
        );
        tree.write("Languages/English/Keys.xml", "<Gun>Pistola</Gun>");
        tree.write("Source/Patch.cs", "class Gun {}");
        tree.write("Textures/notes.txt", "gun texture");
        tree.write(".git/config", "gun = repo");
        tree.write("notes.txt", "a gun in text");
        tree.write("Pic.png", b"\x89PNG\0\0gun\0");
        tree
    }

    fn run(tree: &Tree, options: &crate::file_search::SearchOptions) -> Vec<SearchHit> {
        let (hits, _) = run_with_summary(tree, options);
        hits
    }

    fn run_with_summary(
        tree: &Tree,
        options: &crate::file_search::SearchOptions,
    ) -> (Vec<SearchHit>, SearchSummary) {
        let matcher = build_matcher(options).expect("matcher");
        let filters = filters_of(options);
        let mut hits = Vec::new();
        let summary = search(
            &[tree.root()],
            &matcher,
            &filters,
            &AtomicBool::new(false),
            &mut |batch| {
                hits.extend(batch);
                true
            },
        );
        (hits, summary)
    }

    fn filters_of(options: &crate::file_search::SearchOptions) -> Filters {
        let layout = oxisort_core::SearchLayout {
            data_extension: Some("xml"),
            translations_folder: Some("Languages"),
            source_folder: Some("Source"),
            textures_folder: Some("Textures"),
        };
        Filters::new(options, &layout)
    }

    fn files(hits: &[SearchHit]) -> Vec<&str> {
        hits.iter().map(|hit| hit.file.as_str()).collect()
    }

    #[test]
    fn reports_the_mod_file_line_and_text_of_each_match() {
        let tree = mod_tree();
        let hits = run(&tree, &options("big gun"));
        assert_eq!(
            hits,
            [SearchHit {
                mod_id: Some("mod.a".into()),
                file: "Defs/Things.xml".into(),
                line: 2,
                preview: "<label>Big GUN</label>".into(),
            }]
        );
    }

    #[test]
    fn searches_every_folder_in_order_and_skips_binary_files() {
        let tree = mod_tree();
        let hits = run(&tree, &options("gun"));
        assert_eq!(
            files(&hits),
            [
                ".git/config",
                "About/About.xml",
                "Defs/Things.xml",
                "Languages/English/Keys.xml",
                "Source/Patch.cs",
                "Textures/notes.txt",
                "notes.txt",
            ]
        );
    }

    #[test]
    fn data_files_only_leaves_out_other_extensions() {
        let tree = mod_tree();
        let mut only = options("gun");
        only.data_files_only = true;
        assert_eq!(
            files(&run(&tree, &only)),
            [
                "About/About.xml",
                "Defs/Things.xml",
                "Languages/English/Keys.xml"
            ]
        );
    }

    #[test]
    fn each_skip_option_leaves_out_its_folder() {
        let tree = mod_tree();
        let mut skipping = options("gun");
        skipping.skip_translations = true;
        skipping.skip_git = true;
        skipping.skip_source = true;
        skipping.skip_textures = true;
        assert_eq!(
            files(&run(&tree, &skipping)),
            ["About/About.xml", "Defs/Things.xml", "notes.txt"]
        );
        let mut only_git = options("gun");
        only_git.skip_git = true;
        assert!(!files(&run(&tree, &only_git)).contains(&".git/config"));
        assert!(files(&run(&tree, &only_git)).contains(&"Source/Patch.cs"));
    }

    #[test]
    fn case_sensitive_and_regex_options_change_what_matches() {
        let tree = mod_tree();
        let mut sensitive = options("GUN");
        sensitive.case_sensitive = true;
        assert_eq!(files(&run(&tree, &sensitive)), ["Defs/Things.xml"]);
        let mut pattern = options(r"<(name|author)>");
        pattern.regex = true;
        let hits = run(&tree, &pattern);
        assert_eq!(hits.iter().map(|hit| hit.line).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn a_byte_order_mark_and_crlf_do_not_reach_the_preview() {
        let tree = Tree::new();
        tree.write("a.xml", "\u{feff}<a>needle</a>\r\n<b>needle</b>\r\n");
        let hits = run(&tree, &options("needle"));
        let previews: Vec<_> = hits.iter().map(|hit| hit.preview.as_str()).collect();
        assert_eq!(previews, ["<a>needle</a>", "<b>needle</b>"]);
    }

    #[test]
    fn files_over_the_size_limit_are_left_out() {
        let tree = Tree::new();
        let line = "needle\n";
        let lines = usize::try_from(MAX_FILE_BYTES).expect("size") / line.len() + 1;
        tree.write("big.xml", line.repeat(lines));
        tree.write("small.xml", line);
        let (hits, summary) = run_with_summary(&tree, &options("needle"));
        assert_eq!(files(&hits), ["small.xml"]);
        assert_eq!(summary.files, 1);
    }

    #[test]
    fn long_lines_are_cut_around_the_match() {
        let tree = Tree::new();
        let line = format!("{}needle{}", "a".repeat(500), "b".repeat(500));
        tree.write("a.xml", &line);
        let hits = run(&tree, &options("needle"));
        let preview = &hits[0].preview;
        assert!(preview.starts_with('…') && preview.ends_with('…'));
        assert!(preview.contains("needle"));
        assert!(preview.chars().count() <= PREVIEW_CHARS + 2);
    }

    #[test]
    fn searches_several_roots_keeping_each_one_apart() {
        let first = Tree::new();
        first.write("a.xml", "needle");
        let second = Tree::new();
        second.write("b.xml", "needle");
        let roots = [
            first.root(),
            Root {
                mod_id: None,
                folder: second.0.clone(),
            },
        ];
        let matcher = build_matcher(&options("needle")).expect("matcher");
        let mut hits = Vec::new();
        let summary = search(
            &roots,
            &matcher,
            &Filters::default(),
            &AtomicBool::new(false),
            &mut |batch| {
                hits.extend(batch);
                true
            },
        );
        let owners: Vec<_> = hits.iter().map(|hit| hit.mod_id.clone()).collect();
        assert_eq!(owners, [Some("mod.a".to_string()), None]);
        assert_eq!((summary.files, summary.hits), (2, 2));
    }

    #[test]
    fn hits_arrive_in_batches_and_the_search_stops_at_the_limit() {
        let tree = Tree::new();
        let lines = usize::try_from(MAX_HITS).expect("limit") + 10;
        tree.write("a.xml", "needle\n".repeat(lines));
        let matcher = build_matcher(&options("needle")).expect("matcher");
        let mut batches = Vec::new();
        let summary = search(
            &[tree.root()],
            &matcher,
            &Filters::default(),
            &AtomicBool::new(false),
            &mut |batch| {
                batches.push(batch.len());
                true
            },
        );
        assert!(summary.truncated && !summary.cancelled);
        assert_eq!(summary.hits, MAX_HITS);
        assert!(batches.iter().all(|size| *size <= BATCH_HITS));
        assert_eq!(batches.iter().sum::<usize>(), MAX_HITS as usize);
    }

    #[test]
    fn a_search_cancelled_before_it_starts_finds_nothing() {
        let tree = mod_tree();
        let matcher = build_matcher(&options("gun")).expect("matcher");
        let mut sent = 0;
        let summary = search(
            &[tree.root()],
            &matcher,
            &Filters::default(),
            &AtomicBool::new(true),
            &mut |batch| {
                sent += batch.len();
                true
            },
        );
        assert!(summary.cancelled);
        assert_eq!((sent, summary.hits, summary.files), (0, 0, 0));
    }

    #[test]
    fn cancelling_while_results_stream_stops_the_search() {
        let tree = Tree::new();
        tree.write("a.xml", "needle\n".repeat(BATCH_HITS * 3));
        tree.write("b.xml", "needle");
        let matcher = build_matcher(&options("needle")).expect("matcher");
        let cancel = AtomicBool::new(false);
        let mut sent = 0;
        let summary = search(
            &[tree.root()],
            &matcher,
            &Filters::default(),
            &cancel,
            &mut |batch| {
                sent += batch.len();
                cancel.store(true, Ordering::SeqCst);
                true
            },
        );
        assert!(summary.cancelled && !summary.truncated);
        assert_eq!(sent, BATCH_HITS);
        assert_eq!(summary.hits as usize, BATCH_HITS);
    }

    #[test]
    fn a_listener_that_is_gone_stops_the_search() {
        let tree = Tree::new();
        tree.write("a.xml", "needle\n".repeat(BATCH_HITS * 3));
        let matcher = build_matcher(&options("needle")).expect("matcher");
        let mut calls = 0;
        let summary = search(
            &[tree.root()],
            &matcher,
            &Filters::default(),
            &AtomicBool::new(false),
            &mut |_| {
                calls += 1;
                false
            },
        );
        assert!(summary.cancelled);
        assert_eq!(calls, 1);
    }

    #[test]
    fn a_missing_folder_is_just_empty() {
        let matcher = build_matcher(&options("needle")).expect("matcher");
        let root = Root {
            mod_id: None,
            folder: PathBuf::from("does/not/exist"),
        };
        let summary = search(
            &[root],
            &matcher,
            &Filters::default(),
            &AtomicBool::new(false),
            &mut |_| true,
        );
        assert_eq!(summary, SearchSummary::default());
    }
}
