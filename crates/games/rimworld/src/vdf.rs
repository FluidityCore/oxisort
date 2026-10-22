//! Minimal reader for Steam's `libraryfolders.vdf`.
//!
//! Only extracts library `"path"` values. Steam's own `"apps"` list in that
//! file can be stale, so it is ignored on purpose.

use std::path::PathBuf;

/// Returns every library path listed in a `libraryfolders.vdf` file.
pub fn library_paths(vdf: &str) -> Vec<PathBuf> {
    vdf.lines().filter_map(path_value).collect()
}

/// Parses a `"path"  "<value>"` line, unescaping `\\` to `\`.
fn path_value(line: &str) -> Option<PathBuf> {
    let tokens: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
    match tokens.as_slice() {
        [key, value] if key.eq_ignore_ascii_case("path") => {
            Some(PathBuf::from(value.replace("\\\\", "\\")))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#""libraryfolders"
{
	"0"
	{
		"path"		"D:\\Apps\\Steam"
		"label"		""
		"apps"
		{
			"550"		"16786416676"
		}
	}
	"1"
	{
		"path"		"E:\\SteamLibrary"
	}
}"#;

    #[test]
    fn reads_all_library_paths() {
        assert_eq!(
            library_paths(SAMPLE),
            vec![
                PathBuf::from(r"D:\Apps\Steam"),
                PathBuf::from(r"E:\SteamLibrary")
            ]
        );
    }

    #[test]
    fn ignores_other_keys_and_garbage() {
        assert!(library_paths("\"label\" \"x\"\nnot vdf at all\n\"path\"").is_empty());
    }
}
