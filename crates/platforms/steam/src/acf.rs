//! Reads Steam's `appworkshop_<app_id>.acf`: for every installed Workshop item,
//! its size and when Steam last updated and checked it.
//!
//! Adapted from RimSort app/utils/acf_utils.py (GPL-3.0).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::iter::Peekable;
use std::str::Chars;

/// A parsed VDF block: its entries in file order.
type Block = Vec<(String, Entry)>;

enum Entry {
    Value(String),
    Block(Block),
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Text(String),
    Open,
    Close,
}

/// One installed Workshop item, as the `.acf` records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkshopItem {
    /// The published file id.
    pub id: String,
    /// Bytes on disk.
    pub size: Option<u64>,
    /// Seconds since the Unix epoch of the last update (`timeupdated`).
    pub time_updated: Option<u64>,
    /// Seconds since the Unix epoch of the last time Steam checked the item
    /// (`timetouched`, from the details section).
    pub time_touched: Option<u64>,
}

const MISSING_SECTION: &str = "no AppWorkshop/WorkshopItemsInstalled section";

/// Every item in `WorkshopItemsInstalled`, in file order. Numbers that are
/// missing or invalid are `None`.
pub fn workshop_items(text: &str) -> Result<Vec<WorkshopItem>, String> {
    let root = parse(text.trim_start_matches('\u{feff}'))?;
    let app = child_block(&root, "AppWorkshop").ok_or(MISSING_SECTION)?;
    let installed = child_block(app, "WorkshopItemsInstalled").ok_or(MISSING_SECTION)?;
    let details = child_block(app, "WorkshopItemDetails");
    Ok(installed
        .iter()
        .filter_map(|(id, entry)| {
            let Entry::Block(item) = entry else {
                return None;
            };
            let touched = details
                .and_then(|details| child_block(details, id))
                .and_then(|detail| number(detail, "timetouched"));
            Some(WorkshopItem {
                id: id.clone(),
                size: number(item, "size"),
                time_updated: number(item, "timeupdated"),
                time_touched: touched,
            })
        })
        .collect())
}

/// Seconds since the Unix epoch of each installed item's last update, by
/// published file id. Items without a valid `timeupdated` are left out.
pub fn workshop_times(text: &str) -> Result<HashMap<String, u64>, String> {
    Ok(workshop_items(text)?
        .into_iter()
        .filter_map(|item| Some((item.id, item.time_updated?)))
        .collect())
}

/// The sections of `AppWorkshop` that hold one block per Workshop item.
const ITEM_SECTIONS: [&str; 2] = ["WorkshopItemsInstalled", "WorkshopItemDetails"];

/// Ids of the items that the `.acf` records, installed or in its details, but
/// that are not in `present` (the folders on disk), sorted.
pub fn orphaned_items(text: &str, present: &HashSet<String>) -> Result<Vec<String>, String> {
    let root = parse(text.trim_start_matches('\u{feff}'))?;
    let app = child_block(&root, "AppWorkshop").ok_or(MISSING_SECTION)?;
    let orphans: BTreeSet<&String> = ITEM_SECTIONS
        .iter()
        .filter_map(|section| child_block(app, section))
        .flatten()
        .map(|(id, _)| id)
        .filter(|id| !present.contains(*id))
        .collect();
    Ok(orphans.into_iter().cloned().collect())
}

/// The `.acf` without the items `ids`, in both sections. The rest of the file
/// is kept, written in Steam's usual formatting.
pub fn without_items(text: &str, ids: &[String]) -> Result<String, String> {
    let mut root = parse(text.trim_start_matches('\u{feff}'))?;
    let app = root.iter_mut().find_map(|(name, entry)| match entry {
        Entry::Block(app) if name.eq_ignore_ascii_case("AppWorkshop") => Some(app),
        _ => None,
    });
    for (name, entry) in app.ok_or(MISSING_SECTION)?.iter_mut() {
        let is_section = ITEM_SECTIONS
            .iter()
            .any(|section| name.eq_ignore_ascii_case(section));
        if let (true, Entry::Block(section)) = (is_section, entry) {
            section.retain(|(id, _)| !ids.contains(id));
        }
    }
    let mut out = String::new();
    write_block(&root, 0, &mut out);
    Ok(out)
}

fn write_block(block: &Block, depth: usize, out: &mut String) {
    let indent = "\t".repeat(depth);
    for (key, entry) in block {
        let key = escaped(key);
        match entry {
            Entry::Value(value) => {
                out.push_str(&format!("{indent}\"{key}\"\t\t\"{}\"\n", escaped(value)));
            }
            Entry::Block(inner) => {
                out.push_str(&format!("{indent}\"{key}\"\n{indent}{{\n"));
                write_block(inner, depth + 1, out);
                out.push_str(&format!("{indent}}}\n"));
            }
        }
    }
}

fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

fn number(block: &Block, key: &str) -> Option<u64> {
    child_value(block, key)?.trim().parse().ok()
}

fn child_block<'a>(block: &'a Block, key: &str) -> Option<&'a Block> {
    block.iter().find_map(|(name, entry)| match entry {
        Entry::Block(inner) if name.eq_ignore_ascii_case(key) => Some(inner),
        _ => None,
    })
}

fn child_value<'a>(block: &'a Block, key: &str) -> Option<&'a str> {
    block.iter().find_map(|(name, entry)| match entry {
        Entry::Value(value) if name.eq_ignore_ascii_case(key) => Some(value.as_str()),
        _ => None,
    })
}

fn parse(text: &str) -> Result<Block, String> {
    let tokens = tokenize(text)?;
    parse_block(&mut tokens.into_iter().peekable(), true)
}

/// Entries up to the closing brace (or the end of the file at the top level).
fn parse_block(
    tokens: &mut Peekable<std::vec::IntoIter<Token>>,
    top_level: bool,
) -> Result<Block, String> {
    let mut block = Block::new();
    loop {
        match tokens.next() {
            None if top_level => return Ok(block),
            None => return Err("unexpected end of file, missing '}'".into()),
            Some(Token::Close) if !top_level => return Ok(block),
            Some(Token::Close) => return Err("unexpected '}'".into()),
            Some(Token::Open) => return Err("'{' without a key".into()),
            Some(Token::Text(key)) => {
                let entry = match tokens.next() {
                    Some(Token::Text(value)) => Entry::Value(value),
                    Some(Token::Open) => Entry::Block(parse_block(tokens, false)?),
                    _ => return Err(format!("key \"{key}\" has no value")),
                };
                block.push((key, entry));
            }
        }
    }
}

fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let mut chars = text.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(&c) = chars.peek() {
        match c {
            '"' => {
                chars.next();
                tokens.push(Token::Text(quoted(&mut chars)?));
            }
            '{' | '}' => {
                chars.next();
                tokens.push(if c == '{' { Token::Open } else { Token::Close });
            }
            '/' => skip_comment(&mut chars)?,
            c if c.is_whitespace() => {
                chars.next();
            }
            other => return Err(format!("unexpected character '{other}'")),
        }
    }
    Ok(tokens)
}

fn skip_comment(chars: &mut Peekable<Chars>) -> Result<(), String> {
    chars.next();
    if chars.next() != Some('/') {
        return Err("unexpected character '/'".into());
    }
    for c in chars.by_ref() {
        if c == '\n' {
            break;
        }
    }
    Ok(())
}

/// The rest of a quoted string, after its opening quote.
fn quoted(chars: &mut Peekable<Chars>) -> Result<String, String> {
    let mut text = String::new();
    loop {
        match chars.next() {
            None => return Err("unterminated string".into()),
            Some('"') => return Ok(text),
            Some('\\') => text.push(match chars.next() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some(other) => other,
                None => return Err("unterminated string".into()),
            }),
            Some(c) => text.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\"AppWorkshop\"
{
\t\"appid\"\t\t\"12345\"
\t\"SizeOnDisk\"\t\t\"1203412\"
\t\"NeedsUpdate\"\t\t\"0\"
\t\"WorkshopItemsInstalled\"
\t{
\t\t\"2009463077\"
\t\t{
\t\t\t\"size\"\t\t\"2193452\"
\t\t\t\"timeupdated\"\t\t\"1700000000\"
\t\t\t\"manifest\"\t\t\"123456789012345\"
\t\t}
\t\t\"818773962\"
\t\t{
\t\t\t\"size\"\t\t\"512\"
\t\t\t\"timeupdated\"\t\t\"1600000000\"
\t\t\t\"note\"\t\t\"say \\\"hi\\\" in C:\\\\mods\"
\t\t}
\t\t\"555\"
\t\t{
\t\t\t\"size\"\t\t\"1\"
\t\t}
\t}
\t\"WorkshopItemDetails\"
\t{
\t\t\"2009463077\"
\t\t{
\t\t\t\"timeupdated\"\t\t\"1\"
\t\t\t\"timetouched\"\t\t\"1700000500\"
\t\t}
\t}
}
";

    #[test]
    fn reads_installed_item_times_from_nested_blocks() {
        let times = workshop_times(SAMPLE).expect("valid acf");
        assert_eq!(times.len(), 2);
        assert_eq!(times["2009463077"], 1_700_000_000);
        assert_eq!(times["818773962"], 1_600_000_000);
    }

    #[test]
    fn reads_size_and_both_times_of_each_item() {
        let items = workshop_items(SAMPLE).expect("valid acf");
        let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["2009463077", "818773962", "555"]);
        assert_eq!(
            items[0],
            WorkshopItem {
                id: "2009463077".into(),
                size: Some(2_193_452),
                time_updated: Some(1_700_000_000),
                time_touched: Some(1_700_000_500),
            }
        );
        assert_eq!(items[1].time_touched, None);
        assert_eq!(items[2].time_updated, None);
        assert_eq!(items[2].size, Some(1));
    }

    #[test]
    fn escaped_quotes_and_backslashes_do_not_end_a_string() {
        let root = parse(SAMPLE).expect("valid acf");
        let app = child_block(&root, "AppWorkshop").expect("app");
        let items = child_block(app, "WorkshopItemsInstalled").expect("items");
        let Some((_, Entry::Block(item))) = items.iter().find(|(id, _)| id == "818773962") else {
            panic!("item present");
        };
        assert_eq!(child_value(item, "note"), Some(r#"say "hi" in C:\mods"#));
    }

    #[test]
    fn accepts_bom_and_comments() {
        let text = format!(
            "\u{feff}// header\n{}",
            SAMPLE.replace("\"NeedsUpdate\"", "// inline\n\"NeedsUpdate\"")
        );
        assert_eq!(workshop_times(&text).expect("valid acf").len(), 2);
    }

    #[test]
    fn finds_items_without_a_folder_in_either_section() {
        let present: HashSet<String> = ["818773962".to_string()].into();
        let orphans = orphaned_items(SAMPLE, &present).expect("valid acf");
        assert_eq!(orphans, ["2009463077", "555"]);
    }

    #[test]
    fn removes_items_from_both_sections_and_keeps_the_rest() {
        let ids = ["2009463077".to_string(), "555".to_string()];
        let cleaned = without_items(SAMPLE, &ids).expect("valid acf");
        assert!(!cleaned.contains("2009463077") && !cleaned.contains("\"555\""));
        let items = workshop_items(&cleaned).expect("still valid");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "818773962");
        assert_eq!(items[0].time_updated, Some(1_600_000_000));
        let root = parse(&cleaned).expect("valid acf");
        let app = child_block(&root, "AppWorkshop").expect("app");
        assert_eq!(child_value(app, "SizeOnDisk"), Some("1203412"));
        let details = child_block(app, "WorkshopItemDetails").expect("details");
        assert!(details.is_empty());
    }

    #[test]
    fn escapes_survive_a_rewrite() {
        let rewritten = without_items(SAMPLE, &[]).expect("valid acf");
        let root = parse(&rewritten).expect("valid acf");
        let app = child_block(&root, "AppWorkshop").expect("app");
        let items = child_block(app, "WorkshopItemsInstalled").expect("items");
        let Some((_, Entry::Block(item))) = items.iter().find(|(id, _)| id == "818773962") else {
            panic!("item present");
        };
        assert_eq!(child_value(item, "note"), Some(r#"say "hi" in C:\mods"#));
    }

    #[test]
    fn cleaning_a_file_without_the_section_is_an_error() {
        assert!(without_items("\"Other\" { }", &[]).is_err());
        assert!(orphaned_items("\"Other\" { }", &HashSet::new()).is_err());
    }

    #[test]
    fn missing_section_is_an_error() {
        assert!(workshop_times("\"AppWorkshop\" { \"appid\" \"1\" }").is_err());
    }

    #[test]
    fn malformed_files_are_errors() {
        for broken in [
            "\"AppWorkshop\" {",
            "\"AppWorkshop\" }",
            "\"AppWorkshop\" { \"a\" \"unterminated }",
            "{ }",
            "\"key\"",
            "not vdf",
        ] {
            assert!(workshop_times(broken).is_err(), "{broken}");
        }
    }
}
