//! How a game marks up its mod descriptions, and removing BBCode (Steam) and
//! HTML-like tags from a description.
//!
//! The tag set follows what RimSort converts in app/views/description_widget.py
//! (GPL-3.0); Oxisort drops the tags instead of turning them into HTML.

use serde::Serialize;

/// How the descriptions in a game's mod manifests are marked up, so the UI
/// formats only what the game itself would.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
pub enum DescriptionMarkup {
    /// Formatting tags: Unity rich text (`<b>`, `<color=…>`) and the BBCode
    /// authors copy from their Workshop pages (`[b]`, `[url=…]`).
    Tags,
    /// Plain text: brackets are text, shown as written.
    Plain,
}

/// BBCode tags that are removed; any other `[...]` is text (`[1.5]`, `[WIP]`).
const BB_TAGS: &[&str] = &[
    "b",
    "i",
    "u",
    "strike",
    "spoiler",
    "noparse",
    "url",
    "img",
    "previewyoutube",
    "color",
    "size",
    "font",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "br",
    "p",
    "quote",
    "code",
    "list",
    "olist",
    "*",
    "table",
    "tr",
    "td",
    "th",
    "center",
    "left",
    "right",
];

/// Tags that start a new line, so the text around them is not glued together.
const LINE_TAGS: &[&str] = &[
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "br",
    "p",
    "quote",
    "code",
    "list",
    "olist",
    "*",
    "table",
    "tr",
    "div",
    "li",
    "ul",
    "ol",
    "center",
    "blockquote",
];

/// Longest text between `[` and `]` (or `<` and `>`) that is still a tag.
const MAX_TAG_CHARS: usize = 200;

/// A tag found at the start of a text: its length in bytes and what it is.
struct Tag {
    len: usize,
    name: String,
    closing: bool,
    has_value: bool,
    square: bool,
}

/// `text` without BBCode or HTML tags. Tags that wrap a link or an image
/// (`[img]…[/img]`, `[url]…[/url]`) lose their content too.
pub(crate) fn strip_markup(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(['[', '<']) {
        plain.push_str(&rest[..start]);
        let after = &rest[start..];
        match parse_tag(after) {
            Some(tag) => {
                push_break(&mut plain, &tag);
                rest = &after[tag.len + dropped_content(&after[tag.len..], &tag)..];
            }
            None => {
                plain.push_str(&after[..1]);
                rest = &after[1..];
            }
        }
    }
    plain.push_str(rest);
    plain
}

fn push_break(plain: &mut String, tag: &Tag) {
    if LINE_TAGS.contains(&tag.name.as_str()) {
        plain.push('\n');
    }
}

/// Bytes after an opening `[img]`, `[url]`, `[h1]`… up to its closing tag, which are
/// not text; zero for any other tag or when the closing tag is missing.
fn dropped_content(after_tag: &str, tag: &Tag) -> usize {
    let drops = match tag.name.as_str() {
        "img" | "previewyoutube" => tag.square,
        "url" => !tag.has_value,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => true,
        _ => false,
    };
    if tag.closing || !drops {
        return 0;
    }
    let closing = if tag.square {
        format!("[/{}]", tag.name)
    } else {
        format!("</{}>", tag.name)
    };
    let lower = after_tag.to_ascii_lowercase();
    lower.find(&closing).map_or(0, |end| end + closing.len())
}

/// The tag `text` starts with, if it is a `[bbcode]` or an `<html>` tag.
fn parse_tag(text: &str) -> Option<Tag> {
    let (close, square) = match text.chars().next()? {
        '[' => (']', true),
        '<' => ('>', false),
        _ => return None,
    };
    let end = text.find(close).filter(|&end| end <= MAX_TAG_CHARS)?;
    let inner = &text[1..end];
    if inner.contains(['[', '<', '\n']) {
        return None;
    }
    let closing = inner.starts_with('/');
    let head = inner.trim_start_matches('/');
    let name_end = head.find(['=', ' ']).unwrap_or(head.len());
    let name = head[..name_end].to_ascii_lowercase();
    let known = if square {
        BB_TAGS.contains(&name.as_str())
    } else {
        is_html_name(&name)
    };
    known.then(|| Tag {
        len: end + 1,
        name,
        closing,
        has_value: name_end < head.len() && head.as_bytes()[name_end] == b'=',
        square,
    })
}

/// `br`, `div`, `a`… but not `3` or `-`, so `1 < 2 > 0` stays as written.
fn is_html_name(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::strip_markup;

    #[test]
    fn removes_formatting_tags_and_keeps_their_text() {
        let text = "[b]Bold[/b] and [color=#ff0000]red[/color], [url=https://x.test]a link[/url]";
        assert_eq!(strip_markup(text), "Bold and red, a link");
    }

    #[test]
    fn drops_images_and_bare_urls_with_their_content() {
        let text = "A[img]https://x.test/a.png[/img]B [url]https://x.test[/url]C [IMG]y[/IMG]D";
        assert_eq!(strip_markup(text), "AB C D");
    }

    #[test]
    fn lists_and_breaks_start_new_lines() {
        let text = "Intro[list][*]One[*]Two[/list]a<br>b";
        assert_eq!(
            strip_markup(text),
            "Intro

One
Two
a
b"
        );
    }

    #[test]
    fn headings_are_dropped_with_their_text() {
        assert_eq!(
            strip_markup("[h1]Title[/h1]Intro<h2>Sub</h2>"),
            "
Intro
"
        );
    }

    #[test]
    fn removes_html_like_tags() {
        assert_eq!(
            strip_markup("<p>Hello <a href=\"x\">world</a></p>"),
            "\nHello world\n"
        );
    }

    #[test]
    fn keeps_brackets_and_comparisons_that_are_not_tags() {
        let text = "[1.5] [WIP] 1 < 2 > 0, [b unclosed and <3";
        assert_eq!(strip_markup(text), text);
    }

    #[test]
    fn an_unclosed_image_loses_only_its_tag() {
        assert_eq!(strip_markup("[img]text"), "text");
    }
}
