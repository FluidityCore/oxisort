//! Pure helpers for the launch options: splitting the user's arguments,
//! reading Steam's `VAR=value wrapper %command% args` syntax and building the
//! Steam URL that starts a game.

/// Where the game goes in the launch options, as in Steam's own syntax.
const PLACEHOLDER: &str = "%command%";

/// The launch options split into the parts that start the game.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LaunchCommand {
    /// Environment variables of the launched process (`VAR=value` before `%command%`).
    pub env: Vec<(String, String)>,
    /// A program and its arguments that start the game in its place (the other
    /// words before `%command%`).
    pub wrapper: Vec<String>,
    /// Extra game arguments: the words after `%command%`, or all of them when
    /// there's no `%command%`.
    pub args: Vec<String>,
}

/// Reads the user's launch options. Without `%command%` every word is an extra
/// game argument; with it, the leading `VAR=value` words are variables, the
/// rest before it are the wrapper and the ones after it are game arguments.
/// Adapted from RimSort app/utils/launch_command_parser.py (GPL-3.0)
pub fn parse_launch(text: &str) -> LaunchCommand {
    let mut words = split_args(text);
    let Some(at) = words.iter().position(|word| word == PLACEHOLDER) else {
        return LaunchCommand {
            args: words,
            ..LaunchCommand::default()
        };
    };
    let args = words.split_off(at + 1);
    words.pop();
    let wrapper = words.split_off(leading_assignments(&words));
    let env = words.iter().filter_map(|word| assignment(word)).collect();
    LaunchCommand { env, wrapper, args }
}

/// How many words from the start are `VAR=value`.
fn leading_assignments(words: &[String]) -> usize {
    words
        .iter()
        .take_while(|word| assignment(word).is_some())
        .count()
}

/// `NAME=value` with a shell-style variable name, split at the first `=`.
fn assignment(word: &str) -> Option<(String, String)> {
    let (name, value) = word.split_once('=')?;
    let mut chars = name.chars();
    let valid = chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then(|| (name.to_string(), value.to_string()))
}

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

/// Joins arguments using the quoting syntax accepted by `split_args`.
fn join_args(args: &[String]) -> String {
    args.iter()
        .map(|arg| quote_arg(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quote_arg(arg: &str) -> String {
    if arg.is_empty()
        || arg
            .chars()
            .any(|c| c.is_whitespace() || c == '\'' || c == '"')
    {
        format!("\"{}\"", arg.replace('"', "\"'\"'\""))
    } else {
        arg.to_string()
    }
}

/// Replaces managed key=value arguments while retaining the user's environment and wrapper.
pub fn with_managed_args(text: &str, managed: &[String]) -> LaunchCommand {
    let mut launch = parse_launch(text);
    launch.args.retain(|arg| {
        !managed.iter().any(|owned| match owned.split_once('=') {
            Some((key, _)) => arg.split_once('=').is_some_and(|(name, _)| name == key),
            None => arg == owned,
        })
    });
    launch.args.extend_from_slice(managed);
    launch
}

/// Serializes parsed launch options, including the environment and optional wrapper.
pub fn format_launch(launch: &LaunchCommand) -> String {
    let mut words: Vec<_> = launch
        .env
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    words.extend(launch.wrapper.iter().cloned());
    if !words.is_empty() {
        words.push(PLACEHOLDER.to_string());
    }
    words.extend(launch.args.iter().cloned());
    join_args(&words)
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
    fn formatting_launch_options_preserves_quotes_empty_words_and_the_environment() {
        let launch = LaunchCommand {
            env: vec![("MESSAGE".into(), "he said \"it's ready\"".into())],
            wrapper: vec!["wrapper with spaces".into(), "".into()],
            args: vec![
                "".into(),
                "-folder=C:\\Data's folder".into(),
                "a\"b'c".into(),
            ],
        };
        assert_eq!(parse_launch(&format_launch(&launch)), launch);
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

    fn parsed(text: &str) -> LaunchCommand {
        parse_launch(text)
    }

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn without_the_placeholder_every_word_is_a_game_argument() {
        let launch = parsed("FOO=1 gamemoderun -popupwindow");
        assert_eq!(
            launch.args,
            strings(&["FOO=1", "gamemoderun", "-popupwindow"])
        );
        assert!(launch.env.is_empty());
        assert!(launch.wrapper.is_empty());
    }

    #[test]
    fn empty_options_are_empty() {
        assert_eq!(parsed("  "), LaunchCommand::default());
    }

    #[test]
    fn the_placeholder_alone_adds_nothing() {
        assert_eq!(parsed("%command%"), LaunchCommand::default());
    }

    #[test]
    fn words_after_the_placeholder_are_game_arguments() {
        let launch = parsed("%command% -logfile /tmp/log");
        assert_eq!(launch.args, strings(&["-logfile", "/tmp/log"]));
        assert!(launch.wrapper.is_empty());
    }

    #[test]
    fn variables_before_the_placeholder() {
        let launch = parsed("DXVK_HUD=1 PROTON_LOG=1 %command%");
        assert_eq!(launch.env, pairs(&[("DXVK_HUD", "1"), ("PROTON_LOG", "1")]));
        assert!(launch.wrapper.is_empty());
        assert!(launch.args.is_empty());
    }

    #[test]
    fn a_wrapper_keeps_its_own_arguments() {
        let launch = parsed("mangohud --dlsym %command% -a");
        assert_eq!(launch.wrapper, strings(&["mangohud", "--dlsym"]));
        assert_eq!(launch.args, strings(&["-a"]));
    }

    #[test]
    fn variables_wrapper_and_arguments_together() {
        let launch = parsed("A=1 B=x=y gamemoderun %command% -a -b");
        assert_eq!(launch.env, pairs(&[("A", "1"), ("B", "x=y")]));
        assert_eq!(launch.wrapper, strings(&["gamemoderun"]));
        assert_eq!(launch.args, strings(&["-a", "-b"]));
    }

    #[test]
    fn an_assignment_after_the_wrapper_is_one_of_its_arguments() {
        let launch = parsed("env A=1 wrapper --mode=fast %command%");
        assert_eq!(
            launch.wrapper,
            strings(&["env", "A=1", "wrapper", "--mode=fast"])
        );
        assert!(launch.env.is_empty());
    }

    #[test]
    fn quotes_group_values_and_wrapper_paths() {
        let launch = parsed(r#"NAME="a b" "C:\My Tools\wrap.exe" %command% -dir "C:\My Saves""#);
        assert_eq!(launch.env, pairs(&[("NAME", "a b")]));
        assert_eq!(launch.wrapper, strings(&[r"C:\My Tools\wrap.exe"]));
        assert_eq!(launch.args, strings(&["-dir", r"C:\My Saves"]));
    }

    #[test]
    fn an_empty_value_is_a_variable_too() {
        assert_eq!(parsed("A= %command%").env, pairs(&[("A", "")]));
    }

    #[test]
    fn names_that_are_not_variable_names_are_not_variables() {
        let launch = parsed("-x=1 1A=2 %command%");
        assert!(launch.env.is_empty());
        assert_eq!(launch.wrapper, strings(&["-x=1", "1A=2"]));
    }

    #[test]
    fn a_second_placeholder_is_a_game_argument() {
        let launch = parsed("w %command% a %command%");
        assert_eq!(launch.args, strings(&["a", "%command%"]));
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
