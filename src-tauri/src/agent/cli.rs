//! `oxisort-cli`: the agent tools as terminal commands. Every command prints
//! JSON on stdout; on failure it prints `{"error": …}` on stderr and exits 1.

use std::ffi::OsString;
use std::io::Read;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{Map, Value, json};

use super::Agent;

const ABOUT: &str = "Manage the mods of an Oxisort game or instance from a terminal.";
const LONG_ABOUT: &str = "Manage the mods of an Oxisort game or instance from a terminal, with \
the same data and rules as the app. Every command prints JSON.\n\n\
Changes to the load order (list activate, deactivate, reorder, sort) build a draft that is kept \
between commands; nothing reaches the game until `list save`. Notes, tags and patches are saved \
at once. Patches are written only inside the instance's own patch mod, never in other mods.\n\n\
Typical flow: `mods list --text <name>` to find ids, `list activate <id>`, `list sort`, \
`list validate`, `list save`. To find what breaks the game: `log problems`, then \
`log read --kind error --text <mod>`, or `list test` to start the game with the draft and see \
which mods fail or don't load (games that support it, such as Project Zomboid).\n\n\
The workshop commands act on the user's Steam account through Steam, which must be running: \
`workshop subscribe <workshop ids>`, `workshop unsubscribe <mod ids>`, and \
`workshop export-collection --title <title>` to publish the draft's Workshop mods, in load \
order, as a Workshop collection. Ids that aren't Workshop items are refused before Steam is \
asked.\n\n\
`rules add <id> incompatible <other ids>` records an incompatibility that only a mod's \
description mentions, so `list validate` reports it; `after` and `before` add load-order rules. \
They are the app's rule-editor rules and are saved at once.";

#[derive(Parser)]
#[command(name = "oxisort-cli", version, about = ABOUT, long_about = LONG_ABOUT)]
struct Cli {
    /// Game id, or an instance key such as rimworld@medieval.
    #[arg(long, global = true, default_value = "rimworld")]
    game: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Installed mods, their details, notes and tags.
    #[command(subcommand)]
    Mods(ModsCommand),
    /// The load order being edited (a draft) and saving it to the game.
    #[command(subcommand)]
    List(ListCommand),
    /// Search text in the files of the mods or of the game's config folder.
    Search(SearchArgs),
    /// Patches over other mods, kept in the instance's own patch mod.
    #[command(subcommand)]
    Patches(PatchesCommand),
    /// The game's log files: errors, warnings and the mods they name.
    #[command(subcommand)]
    Log(LogCommand),
    /// Workshop subscriptions and collections on the user's Steam account (Steam must be running).
    #[command(subcommand)]
    Workshop(WorkshopCommand),
    /// The user's own rules: load order and incompatibilities a mod's files don't declare.
    #[command(subcommand)]
    Rules(RulesCommand),
}

#[derive(Subcommand)]
enum RulesCommand {
    /// The user's rules of this game or instance.
    List,
    /// Add rules from a mod to each of the others; saved at once, used by sort and validate.
    Add(RuleArgs),
    /// Remove rules given the same way as `add`.
    Remove(RuleArgs),
}

#[derive(Args)]
struct RuleArgs {
    /// The installed mod the rules belong to.
    id: String,
    /// `after` / `before`: it loads after / before each other mod; `incompatible`: it can't be
    /// active with them.
    #[arg(value_enum)]
    kind: RuleKind,
    #[arg(required = true)]
    others: Vec<String>,
}

#[derive(Clone, Copy, ValueEnum)]
enum RuleKind {
    After,
    Before,
    Incompatible,
}

#[derive(Subcommand)]
enum WorkshopCommand {
    /// Subscribe to Workshop items by published file id; Steam downloads them itself.
    Subscribe {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Unsubscribe from installed Workshop mods by mod id; Steam removes their files itself.
    Unsubscribe {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Publish the draft's active Workshop mods, in load order, as a Workshop collection.
    /// Local and official mods are left out.
    ExportCollection(CollectionArgs),
}

#[derive(Args)]
struct CollectionArgs {
    /// The collection's title (up to 128 bytes).
    #[arg(long)]
    title: String,
    #[arg(long, default_value = "")]
    description: String,
    #[arg(long, value_enum, default_value_t = Visibility::Private)]
    visibility: Visibility,
    /// Update this collection instead of creating a new one.
    #[arg(long)]
    collection_id: Option<String>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Visibility {
    Public,
    Friends,
    Private,
}

#[derive(Subcommand)]
enum LogCommand {
    /// The game's log files, newest first.
    Files,
    /// The log's entries (errors keep their stack trace), filtered and paginated.
    Read(LogReadArgs),
    /// Counts by kind, the mods errors name, and errors and warnings grouped by message.
    Problems {
        /// Log file name; the newest when left out.
        #[arg(long)]
        file: Option<String>,
    },
}

#[derive(Args)]
struct LogReadArgs {
    /// Log file name; the newest when left out.
    #[arg(long)]
    file: Option<String>,
    /// Only entries of this kind.
    #[arg(long, value_enum, default_value_t = LogKind::All)]
    kind: LogKind,
    /// Only entries containing this text (in the line or its trace).
    #[arg(long)]
    text: Option<String>,
    #[arg(long, default_value_t = 0)]
    offset: usize,
    /// Entries per page (1–500).
    #[arg(long, default_value_t = 100)]
    limit: usize,
}

#[derive(Clone, Copy, ValueEnum)]
enum LogKind {
    All,
    Error,
    Warning,
    Exception,
    KeyConflict,
    ModProblem,
}

#[derive(Subcommand)]
enum ModsCommand {
    /// List installed mods with their folder, note and whether they are active.
    List(ModFilter),
    /// One mod's details, description and folder.
    Get { id: String },
    /// Set a mod's tags, color or comment; options left out keep their value.
    Note(NoteArgs),
    /// Add or remove tags on several mods at once.
    Tag(TagArgs),
}

#[derive(Args)]
struct ModFilter {
    /// Text to find in the id, name, authors, summary or comment.
    #[arg(long)]
    text: Option<String>,
    /// Only mods with this tag.
    #[arg(long)]
    tag: Option<String>,
    /// Only active mods.
    #[arg(long, conflicts_with = "inactive")]
    active: bool,
    /// Only inactive mods.
    #[arg(long)]
    inactive: bool,
    #[arg(long, default_value_t = 0)]
    offset: usize,
    /// Mods per page (1–200).
    #[arg(long, default_value_t = 50)]
    limit: usize,
}

#[derive(Args)]
struct NoteArgs {
    id: String,
    /// Replace the tags (comma-separated); --tags "" clears them.
    #[arg(long, value_delimiter = ',')]
    tags: Option<Vec<String>>,
    /// red, orange, yellow, green, blue, purple, pink, gray, or none to clear it.
    #[arg(long)]
    color: Option<String>,
    /// The comment; --comment "" clears it.
    #[arg(long)]
    comment: Option<String>,
}

#[derive(Args)]
struct TagArgs {
    #[arg(required = true)]
    ids: Vec<String>,
    /// Tags to add (comma-separated).
    #[arg(long, value_delimiter = ',')]
    add: Vec<String>,
    /// Tags to remove (comma-separated); removed before adding.
    #[arg(long, value_delimiter = ',')]
    remove: Vec<String>,
}

#[derive(Subcommand)]
enum ListCommand {
    /// The draft's active order and whether it has unsaved changes.
    Status,
    /// Add mods at the end of the active list.
    Activate {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Remove mods from the active list.
    Deactivate {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Set the active order: every active id exactly once.
    Reorder {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Sort the active list with the game's, the community's and the user's rules.
    Sort,
    /// Problems with dependencies, order and game versions.
    Validate,
    /// Write the draft to the game. Refuses if the game's list changed outside the draft.
    Save,
    /// Start the game with the draft (in a throwaway folder, for games that have one) until
    /// every mod has loaded, then close it and report the mods that failed or didn't load.
    /// Waits for the game (up to 10 minutes). Never writes the game's list.
    Test {
        /// Go past the menu: start a new game, play it a few seconds, save it, then start the
        /// game again and continue it (up to 10 minutes each). Project Zomboid and RimWorld.
        #[arg(long)]
        world: bool,
        /// With --world, Project Zomboid only: minutes each start plays (about 20 seconds
        /// without it), on top of the up to 10 it may take to load. Over a minute, the player
        /// sleeps 8 in-game hours halfway and is kept fed and healed.
        #[arg(long, requires = "world", value_parser = clap::value_parser!(u32).range(1..))]
        minutes: Option<u32>,
        /// With --world, Project Zomboid only: times the saved game is continued, each in a
        /// start of the game of its own (1 without it). The test takes the PC that long.
        #[arg(long, requires = "world", value_parser = clap::value_parser!(u32).range(1..))]
        continues: Option<u32>,
        /// With --world, Project Zomboid only: start the game in debug mode. The player gets god
        /// mode, and a mod's Lua error doesn't stop the game in the Lua debugger.
        #[arg(long, requires = "world")]
        debug: bool,
        /// With --world, --debug and --minutes, Project Zomboid only: stress the game as each
        /// start plays, a phase a minute in turn (a horde, a storm, a blizzard, night,
        /// vehicles, travel). The player doesn't sleep.
        #[arg(long, requires = "debug", requires = "minutes")]
        stress: bool,
    },
    /// Measure the draft against variants of it: each run starts the game on a new game in a
    /// throwaway folder and goes through the same scenes (standing still, hordes, traveling).
    /// Takes about three minutes per run; don't use the PC meanwhile. Project Zomboid only.
    Bench {
        /// Runs of the draft and of each variant, alternating. A difference is only clear with
        /// two or more.
        #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u32).range(1..))]
        runs: u32,
        /// `<name>:<changes>`: what the variant changes in the draft, comma-separated: `+<mod id>`
        /// adds a mod at the end, `-<mod id>` removes one, `<option>=<value>` sets a game option
        /// (options.ini). Repeat for several.
        #[arg(long = "variant")]
        variants: Vec<String>,
    },
    /// Drop the draft and start again from the saved list.
    Discard,
}

#[derive(Args)]
struct SearchArgs {
    query: String,
    /// Treat the query as a regular expression.
    #[arg(long)]
    regex: bool,
    #[arg(long)]
    case_sensitive: bool,
    /// Where to search; active and inactive use the draft.
    #[arg(long, value_enum, default_value_t = Scope::All)]
    scope: Scope,
    /// Only the game's data files (e.g. XML).
    #[arg(long)]
    data_files_only: bool,
    #[arg(long)]
    skip_translations: bool,
    #[arg(long)]
    skip_git: bool,
    #[arg(long)]
    skip_source: bool,
    #[arg(long)]
    skip_textures: bool,
    #[arg(long, default_value_t = 0)]
    offset: usize,
    /// Hits per page (1–200).
    #[arg(long, default_value_t = 50)]
    limit: usize,
}

#[derive(Clone, Copy, ValueEnum)]
enum Scope {
    All,
    Active,
    Inactive,
    Config,
}

#[derive(Subcommand)]
enum PatchesCommand {
    /// The instance's patches and their state: ok, review, broken or missingTargets.
    List,
    /// The definitions a mod declares (kind and name), to choose what to patch.
    Defs { mod_id: String },
    /// One definition's XML as its mod wrote it.
    Def {
        mod_id: String,
        kind: String,
        name: String,
    },
    /// How many nodes an XPath finds in the target mods' definitions.
    Check {
        #[arg(long)]
        xpath: String,
        /// Target mod id; repeat for several.
        #[arg(long = "target", required = true)]
        targets: Vec<String>,
    },
    /// Create a patch, or replace one with --id, from PatchOperation <li> items.
    Write(WriteArgs),
    /// Delete a patch.
    Delete { id: String },
    /// Mark a patch as reviewed after its target mods changed.
    Review { id: String },
}

#[derive(Args)]
struct WriteArgs {
    /// The patch to replace; leave out to create one.
    #[arg(long)]
    id: Option<String>,
    #[arg(long, default_value = "")]
    title: String,
    /// Target mod id; repeat for several.
    #[arg(long = "target", required = true)]
    targets: Vec<String>,
    /// File with the operations, or - to read them from standard input.
    #[arg(long)]
    operations: PathBuf,
}

/// Runs `oxisort-cli` with `args` (the program name first) and returns its exit code.
pub fn main(args: impl IntoIterator<Item = OsString>) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            let _ = error.print();
            return error.exit_code();
        }
    };
    match run(cli) {
        Ok(value) => {
            println!("{}", pretty(&value));
            0
        }
        Err(error) => {
            eprintln!("{}", pretty(&json!({ "error": error })));
            1
        }
    }
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

fn run(cli: Cli) -> Result<Value, Value> {
    let config = super::config_dir().map_err(Value::String)?;
    if let Some(package) = super::package::redirecting(&config) {
        return Err(Value::String(super::package::refusal(&package)));
    }
    let (tool, mut args) = tool_call(cli.command).map_err(Value::String)?;
    args.insert("game_id".into(), Value::String(cli.game));
    Agent::new(config)
        .execute_persisted(tool, Value::Object(args))
        .map_err(|error| serde_json::to_value(error).unwrap_or_else(|e| e.to_string().into()))
}

/// The agent tool a command runs and its arguments.
fn tool_call(command: Command) -> Result<(&'static str, Map<String, Value>), String> {
    match command {
        Command::Mods(command) => Ok(mods_call(command)),
        Command::List(command) => Ok(list_call(command)),
        Command::Search(args) => Ok(("search_files", search_args(args))),
        Command::Patches(command) => patches_call(command),
        Command::Log(command) => Ok(log_call(command)),
        Command::Workshop(command) => Ok(workshop_call(command)),
        Command::Rules(command) => Ok(rules_call(command)),
    }
}

fn rules_call(command: RulesCommand) -> (&'static str, Map<String, Value>) {
    let (tool, args) = match command {
        RulesCommand::List => return ("user_rules", Map::new()),
        RulesCommand::Add(args) => ("add_rules", args),
        RulesCommand::Remove(args) => ("remove_rules", args),
    };
    let kind = match args.kind {
        RuleKind::After => "load_after",
        RuleKind::Before => "load_before",
        RuleKind::Incompatible => "incompatible_with",
    };
    let change = json!({ "id": args.id, "kind": kind, "others": args.others });
    (tool, object(change))
}

fn workshop_call(command: WorkshopCommand) -> (&'static str, Map<String, Value>) {
    match command {
        WorkshopCommand::Subscribe { ids } => ("workshop_subscribe", object(json!({ "ids": ids }))),
        WorkshopCommand::Unsubscribe { ids } => {
            ("workshop_unsubscribe", object(json!({ "ids": ids })))
        }
        WorkshopCommand::ExportCollection(args) => {
            let visibility = match args.visibility {
                Visibility::Public => "public",
                Visibility::Friends => "friends_only",
                Visibility::Private => "private",
            };
            let args = json!({ "title": args.title, "description": args.description,
                "visibility": visibility, "collection_id": args.collection_id });
            ("export_collection", without_nulls(args))
        }
    }
}

fn mods_call(command: ModsCommand) -> (&'static str, Map<String, Value>) {
    match command {
        ModsCommand::List(filter) => {
            let active = filter
                .active
                .then_some(true)
                .or(filter.inactive.then_some(false));
            let args = json!({ "text": filter.text, "tag": filter.tag, "active": active,
                "offset": filter.offset, "limit": filter.limit });
            ("list_mods", without_nulls(args))
        }
        ModsCommand::Get { id } => ("get_mod", object(json!({ "id": id }))),
        ModsCommand::Note(note) => ("set_mod_note", note_args(note)),
        ModsCommand::Tag(tag) => (
            "bulk_tag",
            object(json!({ "ids": tag.ids, "add": tag.add, "remove": tag.remove })),
        ),
    }
}

/// Only the options given: a left-out option keeps its value, `none` clears the color.
fn note_args(note: NoteArgs) -> Map<String, Value> {
    let mut args = object(json!({ "id": note.id }));
    if let Some(tags) = note.tags {
        let tags: Vec<String> = tags
            .into_iter()
            .filter(|tag| !tag.trim().is_empty())
            .collect();
        args.insert("tags".into(), json!(tags));
    }
    if let Some(color) = note.color {
        let color = (!color.eq_ignore_ascii_case("none")).then_some(color);
        args.insert("color".into(), json!(color));
    }
    if let Some(comment) = note.comment {
        args.insert("comment".into(), json!(comment));
    }
    args
}

fn list_call(command: ListCommand) -> (&'static str, Map<String, Value>) {
    match command {
        ListCommand::Status => ("status", Map::new()),
        ListCommand::Activate { ids } => {
            ("set_active", object(json!({ "ids": ids, "active": true })))
        }
        ListCommand::Deactivate { ids } => {
            ("set_active", object(json!({ "ids": ids, "active": false })))
        }
        ListCommand::Reorder { ids } => ("reorder", object(json!({ "ids": ids }))),
        ListCommand::Sort => ("sort", Map::new()),
        ListCommand::Validate => ("validate", Map::new()),
        ListCommand::Save => ("save", Map::new()),
        ListCommand::Test { world: false, .. } => ("test_list", Map::new()),
        ListCommand::Test {
            world: true,
            minutes,
            continues,
            debug,
            stress,
        } => (
            "test_list_world",
            without_nulls(json!({
                "minutes": minutes,
                "continues": continues,
                "debug": debug.then_some(true),
                "stress": stress.then_some(true),
            })),
        ),
        ListCommand::Bench { runs, variants } => (
            "bench_list",
            object(json!({ "runs": runs, "variants": variants })),
        ),
        ListCommand::Discard => ("discard", Map::new()),
    }
}

fn log_call(command: LogCommand) -> (&'static str, Map<String, Value>) {
    match command {
        LogCommand::Files => ("log_files", Map::new()),
        LogCommand::Problems { file } => ("log_problems", without_nulls(json!({ "file": file }))),
        LogCommand::Read(args) => {
            let kind = match args.kind {
                LogKind::All => "all",
                LogKind::Error => "error",
                LogKind::Warning => "warning",
                LogKind::Exception => "exception",
                LogKind::KeyConflict => "key-conflict",
                LogKind::ModProblem => "mod-problem",
            };
            let args = json!({ "file": args.file, "kind": kind, "text": args.text,
                "offset": args.offset, "limit": args.limit });
            ("log_read", without_nulls(args))
        }
    }
}

fn search_args(args: SearchArgs) -> Map<String, Value> {
    let scope = match args.scope {
        Scope::All => "all",
        Scope::Active => "active",
        Scope::Inactive => "inactive",
        Scope::Config => "config",
    };
    object(json!({
        "query": args.query, "regex": args.regex, "case_sensitive": args.case_sensitive,
        "scope": scope, "data_files_only": args.data_files_only,
        "skip_translations": args.skip_translations, "skip_git": args.skip_git,
        "skip_source": args.skip_source, "skip_textures": args.skip_textures,
        "offset": args.offset, "limit": args.limit,
    }))
}

fn patches_call(command: PatchesCommand) -> Result<(&'static str, Map<String, Value>), String> {
    Ok(match command {
        PatchesCommand::List => ("list_patches", Map::new()),
        PatchesCommand::Defs { mod_id } => ("list_defs", object(json!({ "mod_id": mod_id }))),
        PatchesCommand::Def { mod_id, kind, name } => (
            "get_def",
            object(json!({ "mod_id": mod_id, "kind": kind, "name": name })),
        ),
        PatchesCommand::Check { xpath, targets } => (
            "validate_xpath",
            object(json!({ "xpath": xpath, "targets": targets })),
        ),
        PatchesCommand::Write(write) => ("write_patch", write_args(write)?),
        PatchesCommand::Delete { id } => ("delete_patch", object(json!({ "patch_id": id }))),
        PatchesCommand::Review { id } => ("review_patch", object(json!({ "patch_id": id }))),
    })
}

fn write_args(write: WriteArgs) -> Result<Map<String, Value>, String> {
    let operations = read_operations(&write.operations)?;
    Ok(without_nulls(
        json!({ "patch_id": write.id, "title": write.title,
        "targets": write.targets, "operations": operations }),
    ))
}

/// The operations from a file, or from standard input for `-`.
fn read_operations(path: &std::path::Path) -> Result<String, String> {
    if path.as_os_str() == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| format!("standard input: {error}"))?;
        return Ok(text);
    }
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

fn without_nulls(value: Value) -> Map<String, Value> {
    let mut map = object(value);
    map.retain(|_, value| !value.is_null());
    map
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
