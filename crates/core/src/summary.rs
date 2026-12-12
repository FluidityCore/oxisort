//! One-line summary of a mod, taken from the start of its description.
//!
//! No translation, network or AI: it cleans the markup of a game that uses
//! tags, skips headings, version banners and links, and keeps the first
//! sentence of the first paragraph that reads like prose.

use crate::markup::{DescriptionMarkup, strip_markup};

/// Longest summary, in characters, ellipsis included.
const MAX_CHARS: usize = 160;

/// Lines that only name a section, compared lowercase and without decoration.
const HEADINGS: &[&str] = &[
    "features",
    "key features",
    "description",
    "mod description",
    "about",
    "about this mod",
    "overview",
    "introduction",
    "changelog",
    "change log",
    "changes",
    "update",
    "updates",
    "what's new",
    "news",
];

/// Words a version banner may have around its number: "Updated for RimWorld 1.5".
const BANNER_WORDS: &[&str] = &[
    "version",
    "ver",
    "update",
    "updated",
    "for",
    "to",
    "now",
    "supports",
    "compatible",
    "with",
    "rimworld",
];

/// Longest line that can still be a version banner, in characters.
const MAX_BANNER_CHARS: usize = 40;

/// A line with a link and fewer words than this is a label for the link.
const MIN_LINK_LINE_WORDS: usize = 4;

/// Characters that start a list item.
const BULLETS: &str = "-*+>•·▪►●○◦–—";

/// Words before a period that does not end a sentence.
const ABBREVIATIONS: &[&str] = &["e.g", "i.e", "vs"];

/// How a line of the cleaned description counts.
enum Line {
    Text(String),
    /// Blank, decoration, heading, banner or link: ends the paragraph.
    Break,
}

/// The summary of `description`, written in `markup`, or `None` when it has no
/// prose to take one from.
pub fn summarize(description: &str, markup: DescriptionMarkup) -> Option<String> {
    let text = match markup {
        DescriptionMarkup::Tags => strip_markup(description),
        DescriptionMarkup::Plain => description.to_string(),
    };
    let paragraph = first_paragraph(&text)?;
    let summary = truncate(first_sentence(&paragraph), MAX_CHARS);
    (summary.chars().filter(|c| c.is_alphanumeric()).count() >= 3).then_some(summary)
}

/// The first run of prose lines, joined by spaces.
fn first_paragraph(text: &str) -> Option<String> {
    let mut paragraph: Vec<String> = Vec::new();
    for line in text.lines() {
        match classify(line) {
            Line::Text(text) => paragraph.push(text),
            Line::Break if paragraph.is_empty() => {}
            Line::Break => break,
        }
    }
    (!paragraph.is_empty()).then(|| paragraph.join(" "))
}

fn classify(line: &str) -> Line {
    let (without_links, had_link) = remove_links(line);
    let text = strip_bullet(&without_links);
    let words = text.split_whitespace().count();
    let is_break = !text.chars().any(char::is_alphanumeric)
        || is_heading(text)
        || is_version_banner(text)
        || (had_link && words < MIN_LINK_LINE_WORDS);
    if is_break {
        return Line::Break;
    }
    Line::Text(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// `line` without `http(s)://…` and `www.…` words, and whether it had any.
fn remove_links(line: &str) -> (String, bool) {
    let is_link = |word: &&str| {
        let word = word.to_ascii_lowercase();
        word.starts_with("http://") || word.starts_with("https://") || word.starts_with("www.")
    };
    let words: Vec<&str> = line.split_whitespace().collect();
    let kept: Vec<&str> = words.iter().copied().filter(|w| !is_link(w)).collect();
    (kept.join(" "), kept.len() != words.len())
}

/// `text` without a list marker (`-`, `*`, `•`…) at the start.
fn strip_bullet(text: &str) -> &str {
    text.trim()
        .trim_start_matches(|c: char| BULLETS.contains(c))
        .trim_start()
}

/// The text of a line without decoration around it: `★ Features: ★` -> `features`.
fn bare(text: &str) -> String {
    text.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn is_heading(text: &str) -> bool {
    HEADINGS.contains(&bare(text).as_str())
}

/// "v1.5", "Version 1.5.2", "[1.5]", "Updated for RimWorld 1.5".
fn is_version_banner(text: &str) -> bool {
    if text.chars().count() > MAX_BANNER_CHARS {
        return false;
    }
    let words: Vec<String> = text.split_whitespace().map(bare).collect();
    words.iter().any(|w| is_version_number(w))
        && words
            .iter()
            .all(|w| is_version_number(w) || BANNER_WORDS.contains(&w.as_str()))
}

fn is_version_number(word: &str) -> bool {
    let digits = word.strip_prefix('v').unwrap_or(word);
    digits.starts_with(|c: char| c.is_ascii_digit())
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// Up to and including the first full stop, `!` or `?` followed by a space
/// or the end, or the first CJK terminator.
fn first_sentence(paragraph: &str) -> &str {
    let mut chars = paragraph.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let end = i + c.len_utf8();
        let ends = match c {
            '。' | '！' | '？' => true,
            '.' | '!' | '?' => {
                chars.peek().is_none_or(|(_, next)| next.is_whitespace())
                    && !is_abbreviation(&paragraph[..i])
            }
            _ => false,
        };
        if ends {
            return &paragraph[..end];
        }
    }
    paragraph
}

/// The text before a `.` ends in "e.g" or "i.e".
fn is_abbreviation(before: &str) -> bool {
    let last = before
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default();
    ABBREVIATIONS.contains(&last.to_lowercase().as_str())
}

/// At most `max` characters, cut at a word boundary with "…" when it was longer.
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let head: String = text.chars().take(max - 1).collect();
    let next_is_space = text.chars().nth(max - 1).is_some_and(char::is_whitespace);
    let cut = match head.rfind(char::is_whitespace) {
        Some(space) if !next_is_space => &head[..space],
        _ => &head,
    };
    let cut = cut.trim_end_matches(|c: char| c.is_whitespace() || ",;:-".contains(c));
    format!("{cut}…")
}

#[cfg(test)]
mod tests {
    use super::{DescriptionMarkup, summarize};

    fn summary(text: &str) -> Option<String> {
        summarize(text, DescriptionMarkup::Tags)
    }

    #[test]
    fn takes_the_first_sentence_of_a_plain_description() {
        let text = "Adds a new colony event. It also changes raids.\nSecond line.";
        assert_eq!(summary(text).as_deref(), Some("Adds a new colony event."));
    }

    #[test]
    fn strips_steam_bbcode_headings_and_images() {
        let text = "[img]https://i.imgur.com/a.png[/img]\n[h1]Vanilla Weapons Expanded[/h1]\n\
            [b]Vanilla Weapons Expanded[/b] adds [i]thirty[/i] new weapons to the game! \
            Enjoy.\n[url=https://x.test]Support me[/url]";
        assert_eq!(
            summary(text).as_deref(),
            Some("Vanilla Weapons Expanded adds thirty new weapons to the game!")
        );
    }

    #[test]
    fn skips_a_features_heading_and_takes_the_list_text() {
        let text = "Features:\n- Adds a smithing bench for modders.\n- Faster crafting.";
        assert_eq!(
            summary(text).as_deref(),
            Some("Adds a smithing bench for modders.")
        );
    }

    #[test]
    fn skips_headings_banners_decoration_and_link_lines() {
        let text = "=========\n★ About ★\nv1.5\nUpdated for RimWorld 1.5\n---\n\
            https://steamcommunity.com/sharedfiles/filedetails/?id=1\n\
            Discord: https://discord.gg/abc\n🔥🔥🔥\n\
            Lets colonists plant trees in any biome.";
        assert_eq!(
            summary(text).as_deref(),
            Some("Lets colonists plant trees in any biome.")
        );
    }

    #[test]
    fn a_paragraph_ends_at_a_blank_line_or_a_heading() {
        let text = "Pawns can now\nhug each other\n\nChangelog\nFixed things.";
        assert_eq!(
            summary(text).as_deref(),
            Some("Pawns can now hug each other")
        );
    }

    #[test]
    fn keeps_versions_and_abbreviations_inside_a_sentence() {
        let text = "Works with RimWorld 1.5 and e.g. Harmony 2.3. Not for 1.4.";
        assert_eq!(
            summary(text).as_deref(),
            Some("Works with RimWorld 1.5 and e.g. Harmony 2.3.")
        );
    }

    #[test]
    fn cuts_a_very_long_first_sentence_on_a_word_boundary() {
        let text = "This mod adds a very long list of things to do with your colonists, \
            including cooking, crafting, hauling, cleaning, researching, healing, \
            socializing, building and many more jobs that were not in the game before";
        let result = summary(text).expect("a summary");
        assert!(result.ends_with('…'));
        assert!(result.chars().count() <= 160);
        let body = result.trim_end_matches('…');
        assert!(text.starts_with(body));
        let next = text[body.len()..].chars().next();
        assert!(
            !next.is_some_and(char::is_alphanumeric),
            "cut inside a word: {result}"
        );
    }

    #[test]
    fn handles_non_english_text() {
        assert_eq!(
            summary("Añade nuevos eventos a la colonia. También cambia las incursiones.")
                .as_deref(),
            Some("Añade nuevos eventos a la colonia.")
        );
        assert_eq!(
            summary("[b]新しい武器を追加します。[/b]他にもあります。").as_deref(),
            Some("新しい武器を追加します。")
        );
    }

    #[test]
    fn cuts_text_without_spaces_at_the_limit() {
        let text = "あ".repeat(300);
        let result = summary(&text).expect("a summary");
        assert_eq!(result.chars().count(), 160);
        assert!(result.ends_with('…'));
    }

    #[test]
    fn empty_or_garbage_descriptions_have_no_summary() {
        for text in [
            "",
            "   \n\n ",
            "[b][/b]",
            "=====\n-----",
            "🔥🔥🔥",
            "v1.5",
            "Features:",
        ] {
            assert_eq!(summary(text), None, "{text:?}");
        }
        assert_eq!(summary("https://example.test/a\nwww.example.test"), None);
    }

    #[test]
    fn a_plain_description_keeps_its_brackets() {
        let text = "Press [B] on a recipe to craft it. Nothing else.";
        assert_eq!(
            summarize(text, DescriptionMarkup::Plain).as_deref(),
            Some("Press [B] on a recipe to craft it.")
        );
    }
}
