use super::*;
use crate::test_support::TempDir;

const VM_ARGS: &str = r#"{"vmArgs": ["-agentlib:zbNative", "-Xmx3072m"]}"#;

fn hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text))
}

/// A game set up for ZombieBuddy, the agent mod, a Java mod with a JAR in
/// `42/` and another in `42.22/`, one whose `common/mod.info` names a JAR
/// in `42/`, and a mod without Java code. The game is 42.22.2.
fn fixture(name: &str) -> (TempDir, GamePaths) {
    let tmp = TempDir::new(name);
    tmp.write("game/ZombieBuddy.jar", "agent 2");
    tmp.write("game/zbNative.dll", "");
    tmp.write("game/ProjectZomboid64.json", VM_ARGS);
    tmp.write("Zomboid/version.txt", "42.22.2 test");
    let mods = "Zomboid/mods";
    tmp.write(
        &format!("{mods}/ZombieBuddy/42/mod.info"),
        "id=ZombieBuddy\njavaJarFile=../libs/ZombieBuddy.jar",
    );
    tmp.write(
        &format!("{mods}/ZombieBuddy/libs/ZombieBuddy.jar"),
        "agent 2",
    );
    for version in ["42", "42.22"] {
        let dir = format!("{mods}/TestJava/{version}");
        let info = "id=TestJava\njavaJarFile=media/java/client/TestJava.jar";
        tmp.write(&format!("{dir}/mod.info"), info);
        let jar = format!("{dir}/media/java/client/TestJava.jar");
        tmp.write(&jar, &format!("jar {version}"));
    }
    tmp.write(
        &format!("{mods}/TestCommon/common/mod.info"),
        "id=TestCommon\njavaJarFile=media/java/client/TestCommon.jar",
    );
    let common_jar = format!("{mods}/TestCommon/42/media/java/client/TestCommon.jar");
    tmp.write(&common_jar, "common jar");
    tmp.write(&format!("{mods}/TestLua/42/mod.info"), "id=TestLua");
    let paths = crate::paths_for_game(tmp.path().join("game"), Some(tmp.path().join("Zomboid")));
    (tmp, paths)
}

/// An approvals file deciding on the JARs with these contents.
fn write_approvals(tmp: &TempDir, decisions: &[(&str, bool)]) -> PathBuf {
    let entries: Vec<String> = decisions
        .iter()
        .map(|(jar, decision)| {
            format!(
                r#"{{"id": "Test", "workshop_id": 1, "jar_hash": "{}", "decision": {decision}}}"#,
                hash(jar)
            )
        })
        .collect();
    let json = format!(r#"{{"formatVersion": 2, "mods": [{}]}}"#, entries.join(","));
    tmp.write("approvals.json", &json);
    tmp.path().join("approvals.json")
}

/// Mod id, code, severity and details of each issue, sorted.
fn found(paths: &GamePaths, approvals: &Path) -> Vec<(String, String, Severity, Vec<String>)> {
    let mods = crate::scan(paths).mods;
    let mut found: Vec<_> = issues(paths, &mods, Some(&WINDOWS), Some(approvals))
        .into_iter()
        .map(|issue| {
            let IssueKind::GameSpecific { code } = issue.kind else {
                panic!("unexpected kind {:?}", issue.kind);
            };
            (issue.mod_id.id, code, issue.severity, issue.related)
        })
        .collect();
    found.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    found
}

fn entry(
    id: &str,
    code: &str,
    severity: Severity,
    related: &[&str],
) -> (String, String, Severity, Vec<String>) {
    let related = related.iter().map(|detail| detail.to_string()).collect();
    (id.into(), code.into(), severity, related)
}

#[test]
fn hashes_like_sha256sum() {
    let tmp = TempDir::new("zb-hash");
    tmp.write("abc", "abc");
    assert_eq!(
        sha256(&tmp.path().join("abc")).as_deref(),
        Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
}

#[test]
fn scanner_keeps_the_jar_of_the_version_folder_in_use() {
    let (_tmp, paths) = fixture("zb-scan");
    let mods = crate::scan(&paths).mods;
    let jar = |id: &str| {
        let found = mods
            .iter()
            .find(|found| found.id.id == id)
            .expect("scanned");
        found.extra["java_jar"].as_str().map(String::from)
    };
    assert_eq!(jar("ZombieBuddy").as_deref(), Some("libs/ZombieBuddy.jar"));
    assert_eq!(
        jar("TestJava").as_deref(),
        Some("42.22/media/java/client/TestJava.jar")
    );
    assert_eq!(
        jar("TestCommon").as_deref(),
        Some("42/media/java/client/TestCommon.jar")
    );
    assert_eq!(jar("TestLua"), None);
}

#[test]
fn an_approved_jar_of_the_version_folder_in_use_is_not_flagged() {
    let (tmp, paths) = fixture("zb-approved");
    let approvals = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", true)]);
    assert_eq!(found(&paths, &approvals), []);
}

#[test]
fn unapproved_and_rejected_jars_are_flagged() {
    let (tmp, paths) = fixture("zb-unapproved");
    let approvals = write_approvals(&tmp, &[("jar 42", true), ("common jar", false)]);
    assert_eq!(
        found(&paths, &approvals),
        [
            entry(
                "TestCommon",
                REJECTED,
                Severity::Error,
                &["42/media/java/client/TestCommon.jar"]
            ),
            entry(
                "TestJava",
                NOT_APPROVED,
                Severity::Warning,
                &["42.22/media/java/client/TestJava.jar"]
            ),
        ]
    );
}

#[test]
fn without_an_approvals_file_every_java_mod_but_the_agent_is_unapproved() {
    let (tmp, paths) = fixture("zb-no-approvals");
    let codes: Vec<(String, String)> = found(&paths, &tmp.path().join("missing.json"))
        .into_iter()
        .map(|(id, code, _, _)| (id, code))
        .collect();
    assert_eq!(
        codes,
        [
            ("TestCommon".to_string(), NOT_APPROVED.to_string()),
            ("TestJava".to_string(), NOT_APPROVED.to_string()),
        ]
    );
}

#[test]
fn server_only_jars_need_no_approval() {
    let (tmp, paths) = fixture("zb-server-only");
    tmp.write(
        "Zomboid/mods/TestServer/42/mod.info",
        "id=TestServer\njavaJarFile=media/java/server/TestServer.jar",
    );
    tmp.write(
        "Zomboid/mods/TestServer/42/media/java/server/TestServer.jar",
        "server jar",
    );
    let approvals = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", true)]);
    assert_eq!(found(&paths, &approvals), []);
}

/// Signs both test JARs by `author` and trusts the author `trusted`.
fn sign_jars(tmp: &TempDir, author: &str, trusted: &str) {
    let zbs = format!("ZBS\nSteamID64:{author}\nSignature:00ff\n");
    tmp.write(
        "Zomboid/mods/TestJava/42.22/media/java/client/TestJava.jar.zbs",
        &zbs,
    );
    tmp.write(
        "Zomboid/mods/TestCommon/42/media/java/client/TestCommon.jar.zbs",
        &zbs,
    );
    let config = format!(r#"{{"trusted_authors": [{trusted}], "auto_fix_mod_order": true}}"#);
    tmp.write("config.json", &config);
}

#[test]
fn jars_signed_by_a_trusted_author_need_no_approval() {
    let (tmp, paths) = fixture("zb-trusted");
    sign_jars(
        &tmp,
        "76561199113018152",
        "76561198205856420, 76561199113018152",
    );
    let approvals = write_approvals(&tmp, &[("common jar", false)]);
    assert_eq!(found(&paths, &approvals), []);
}

#[test]
fn jars_signed_by_another_author_still_need_approval() {
    let (tmp, paths) = fixture("zb-untrusted");
    sign_jars(&tmp, "76561199113018152", "76561198205856420");
    let approvals = write_approvals(&tmp, &[("common jar", true)]);
    assert_eq!(
        found(&paths, &approvals),
        [entry(
            "TestJava",
            NOT_APPROVED,
            Severity::Warning,
            &["42.22/media/java/client/TestJava.jar"]
        )]
    );
}

#[test]
fn an_unreadable_approvals_file_is_skipped() {
    let (tmp, paths) = fixture("zb-bad-approvals");
    tmp.write("approvals.json", "not json");
    assert_eq!(found(&paths, &tmp.path().join("approvals.json")), []);
}

#[test]
fn it_asks_only_about_undecided_jars_not_signed_by_a_trusted_author() {
    let (tmp, paths) = fixture("zb-would-ask");
    let mods = crate::scan(&paths).mods;
    let decided = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", false)]);
    assert!(!would_ask(&mods, Some(&decided)));
    let undecided = write_approvals(&tmp, &[("common jar", true)]);
    assert!(would_ask(&mods, Some(&undecided)));
    sign_jars(&tmp, "76561199113018152", "76561199113018152");
    assert!(!would_ask(&mods, Some(&undecided)));
}

#[test]
fn it_names_the_java_mods_signed_by_a_trusted_author() {
    let (tmp, paths) = fixture("zb-trusted-code");
    let mods = crate::scan(&paths).mods;
    let approvals = write_approvals(&tmp, &[]);
    assert!(trusted_code(&mods, Some(&approvals)).is_empty());
    sign_jars(&tmp, "76561199113018152", "76561199113018152");
    tmp.write(
        "Zomboid/mods/TestCommon/42/media/java/client/TestCommon.jar.zbs",
        "ZBS\nSteamID64:76561198205856420\n",
    );
    assert_eq!(trusted_code(&mods, Some(&approvals)), ["TestJava"]);
    assert!(trusted_code(&mods, None).is_empty());
}

#[test]
fn without_readable_decisions_it_would_ask() {
    let (tmp, paths) = fixture("zb-would-ask-unread");
    let mods = crate::scan(&paths).mods;
    tmp.write("approvals.json", "not json");
    assert!(would_ask(&mods, Some(&tmp.path().join("approvals.json"))));
    assert!(would_ask(&mods, None));
}

#[test]
fn a_missing_agent_file_is_an_error() {
    let (tmp, paths) = fixture("zb-no-jar");
    let approvals = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", true)]);
    fs::remove_file(paths.game_dir.join("ZombieBuddy.jar")).expect("remove");
    assert_eq!(
        found(&paths, &approvals),
        [entry(
            "ZombieBuddy",
            NOT_INSTALLED,
            Severity::Error,
            &["ZombieBuddy.jar"]
        )]
    );
}

#[test]
fn a_launcher_without_the_agent_is_an_error() {
    let (tmp, paths) = fixture("zb-no-arg");
    let approvals = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", true)]);
    let expected = [entry(
        "ZombieBuddy",
        NOT_INSTALLED,
        Severity::Error,
        &["ProjectZomboid64.json: -agentlib:zbNative"],
    )];
    tmp.write(
        "game/ProjectZomboid64.json",
        r#"{"vmArgs": ["-agentlib:zbNativeX"]}"#,
    );
    assert_eq!(found(&paths, &approvals), expected);
    fs::remove_file(paths.game_dir.join("ProjectZomboid64.json")).expect("remove");
    assert_eq!(found(&paths, &approvals), expected);
    let with_options = r#"{"vmArgs": ["-agentlib:zbNative=policy=deny-new"]}"#;
    tmp.write("game/ProjectZomboid64.json", with_options);
    assert_eq!(found(&paths, &approvals), []);
}

#[test]
fn an_agent_older_than_the_workshop_one_is_a_warning() {
    let (tmp, paths) = fixture("zb-outdated");
    let approvals = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", true)]);
    tmp.write("game/ZombieBuddy.jar", "agent 1");
    assert_eq!(
        found(&paths, &approvals),
        [entry("ZombieBuddy", OUTDATED, Severity::Warning, &[])]
    );
}

#[test]
fn the_agent_is_only_checked_when_its_mod_is_active() {
    let (tmp, paths) = fixture("zb-inactive");
    fs::remove_file(paths.game_dir.join("ZombieBuddy.jar")).expect("remove");
    let mods: Vec<Mod> = crate::scan(&paths)
        .mods
        .into_iter()
        .filter(|found| found.id.id != MOD_ID)
        .collect();
    let approvals = write_approvals(&tmp, &[("jar 42.22", true), ("common jar", true)]);
    assert_eq!(issues(&paths, &mods, Some(&WINDOWS), Some(&approvals)), []);
    let all = crate::scan(&paths).mods;
    assert_eq!(issues(&paths, &all, None, Some(&approvals)), []);
}

#[test]
fn a_test_s_agent_skips_unapproved_jars_and_keeps_the_other_options() {
    let (tmp, paths) = fixture("zombie-buddy-unattended");
    let agent = || unattended(&paths.game_dir, &WINDOWS);
    assert_eq!(
        agent().as_deref(),
        Some("-agentlib:zbNative=policy=deny-new")
    );
    let config = "game/ProjectZomboid64.json";
    tmp.write(
        config,
        r#"{"vmArgs": ["-agentlib:zbNative=verbosity=1,policy=allow-all"]}"#,
    );
    assert_eq!(
        agent().as_deref(),
        Some("-agentlib:zbNative=verbosity=1,policy=deny-new")
    );
    // Not set up: the JVM wouldn't start with an agent it can't find.
    tmp.write(config, r#"{"vmArgs": ["-Xmx3072m"]}"#);
    assert_eq!(agent(), None);
    tmp.write(config, VM_ARGS);
    fs::remove_file(paths.game_dir.join("zbNative.dll")).unwrap();
    assert_eq!(agent(), None);
}
