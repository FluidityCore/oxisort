//! Pure helpers for the launch options: splitting the user's arguments and
//! building the Steam URL that starts a game.

/// Splits the user's arguments the way a shell would, minus escapes (so Windows
/// paths keep their backslashes): whitespace separates arguments, and single or
/// double quotes group words — including spaces — into one argument.
pub fn split_args(text: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut started = false;
    let mut quote: Option<char> = None;
    for c in text.chars() {
        match (quote, c) {
            (Some(open), c) if c == open => quote = None,
            (Some(_), c) => current.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started {
                    args.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            (None, c) => {
                current.push(c);
                started = true;
            }
        }
    }
    if started {
        args.push(current);
    }
    args
}

/// The URL Steam opens to start `app_id`. With arguments it uses the form that
/// carries launch options: `steam://run/<id>//<options>/`.
pub fn steam_url(app_id: u32, args: &[String]) -> String {
    if args.is_empty() {
        return format!("steam://rungameid/{app_id}");
    }
    format!(
        "steam://run/{app_id}//{}/",
        percent_encode(&join_args(args))
    )
}

/// Joins arguments into one command line, quoting those that contain spaces.
fn join_args(args: &[String]) -> String {
    let quoted = args.iter().map(|arg| {
        if arg.chars().any(char::is_whitespace) {
            format!("\"{arg}\"")
        } else {
            arg.clone()
        }
    });
    quoted.collect::<Vec<_>>().join(" ")
}

fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn arguments_split_on_whitespace() {
        assert_eq!(split_args("  -a   -b\t-c "), strings(&["-a", "-b", "-c"]));
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn quotes_group_words_and_are_dropped() {
        let args = split_args(r#"-savedatafolder="C:\My Saves" 'a b' "#);
        assert_eq!(args, strings(&[r"-savedatafolder=C:\My Saves", "a b"]));
    }

    #[test]
    fn an_empty_quoted_argument_is_kept() {
        assert_eq!(split_args(r#"-a "" -b"#), strings(&["-a", "", "-b"]));
    }

    #[test]
    fn an_unclosed_quote_runs_to_the_end() {
        assert_eq!(split_args(r#"-a "b c"#), strings(&["-a", "b c"]));
    }

    #[test]
    fn backslashes_are_kept() {
        assert_eq!(split_args(r"C:\Games\x"), strings(&[r"C:\Games\x"]));
    }

    #[test]
    fn no_arguments_use_the_plain_steam_url() {
        assert_eq!(steam_url(294100, &[]), "steam://rungameid/294100");
    }

    #[test]
    fn arguments_go_url_encoded_in_the_run_url() {
        let url = steam_url(294100, &strings(&["-modlist", "a,b", "-name=x&y"]));
        assert_eq!(url, "steam://run/294100//-modlist%20a%2Cb%20-name%3Dx%26y/");
    }

    #[test]
    fn arguments_with_spaces_stay_quoted() {
        let url = steam_url(1, &strings(&["-dir", r"C:\My Saves"]));
        assert_eq!(url, "steam://run/1//-dir%20%22C%3A%5CMy%20Saves%22/");
    }

    #[test]
    fn non_ascii_text_is_encoded_per_byte() {
        assert_eq!(steam_url(1, &strings(&["ñ"])), "steam://run/1//%C3%B1/");
    }
}
