//! The fence list an ask is hidden by, as the daemon reads it: missing,
//! of a version it doesn't know or unreadable, every ask is refused unseen,
//! the answer saying whether it was there and the journal why; and the
//! files it empties named only at version 2, so a daemon from before them
//! refuses rather than ignoring them. And the rows a machine hides of its
//! own beside the list's: hidden as the list's are, and every ask refused
//! where one is no path under home.

use std::path::Path;

use super::{
    LISTED, answer, found, holds, put_up, released, released_beside, released_with, saying,
    stored_bash,
};
use crate::common::{FENCE_LIST, Running};

#[test]
fn an_ask_is_refused_unseen_without_the_fences_list_or_with_one_it_cant_read() {
    let running = Running::releasing("asks-unfenced", &[LISTED]);
    let bash = stored_bash();
    let argv = saying(&bash);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let list = running.fence_list();
    std::fs::remove_file(&list).unwrap();
    let missing = "c123456789abcdef0123456789abcdef";
    put_up(&running, missing, LISTED, &argv);
    let answered = answer(&running, missing);
    assert_eq!(answered["state"], "refused", "the answer: {answered}");
    assert_eq!(
        answered["why"],
        "no fence list to hide by, and no ask writes one; tell your orchestrator, as a finding",
        "the answer: {answered}"
    );
    // Every unread list's line opens with the list's path, so a missing
    // one says nothing of it.
    let logged = running.logged();
    let unread = format!("passwords: {} ", list.display());
    assert!(
        !logged.contains(&unread),
        "a missing list was said to be unread: {logged}"
    );
    // A list that's there but can't be read is told apart from one
    // missing, in the answer and in the journal: one of a version it
    // doesn't know, said in a shape this can't read, one not JSON, one
    // not that version's form, one it can't read at all and one whose
    // patterns don't make. Each reads only what the journal says after
    // its own ask, as the list's own line, since the refusal's says
    // "can't read" too.
    let unmade = FENCE_LIST.replacen("\"sshKept\": [", "\"sshKept\": [\"(\", ", 1);
    let cases = [
        (
            "d123456789abcdef0123456789abcdef",
            "is version 3",
            r#"{"version": 3, "home": [{}]}"#,
        ),
        (
            "e123456789abcdef0123456789abcdef",
            "isn't a fence list",
            "{ not json",
        ),
        (
            "f123456789abcdef0123456789abcdef",
            "isn't version 2's form",
            r#"{"version": 2}"#,
        ),
        ("0223456789abcdef0123456789abcdef", "can't be read", ""),
        (
            "1223456789abcdef0123456789abcdef",
            "can't make",
            unmade.as_str(),
        ),
    ];
    for (id, told, text) in cases {
        if text.is_empty() {
            std::fs::remove_file(&list).unwrap();
            std::fs::create_dir(&list).unwrap();
        } else {
            let _ = std::fs::remove_dir(&list);
            std::fs::write(&list, text).unwrap();
        }
        let before = running.logged().len();
        put_up(&running, id, LISTED, &argv);
        let answered = answer(&running, id);
        assert_eq!(answered["why"], UNREAD, "the answer: {answered}");
        let logged = running.logged();
        let said = format!("passwords: {} {told}", list.display());
        assert!(
            logged[before..].contains(&said),
            "the journal doesn't say the list {told}: {logged}"
        );
    }
    assert!(!released(&running), "the manager was asked to release");
}

/// Why an ask is refused while the fence's list is there but unread, to
/// its end: no ask mends a list, so it names who hears of it.
const UNREAD: &str = "a fence list this daemon can't read: its journal says why, and no ask \
     mends it; tell your orchestrator, as a finding";

#[test]
fn a_fence_list_of_version_2_hides_what_version_1_does_and_empties() {
    let running = Running::releasing("asks-fence-two", &[LISTED]);
    let args = released_with(&running, "2223456789abcdef0123456789abcdef");
    let docker = std::fs::canonicalize(running.folder.join("home/.docker/config.json")).unwrap();
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            &running.folder.join("runtime/passwords/emptied.json"),
            &docker,
        ],
    );
    let secret = std::fs::canonicalize(running.folder.join("home/.secret-file")).unwrap();
    holds(
        &args,
        &[Path::new("--ro-bind"), Path::new("/dev/null"), &secret],
    );
}

#[test]
fn a_list_naming_emptied_files_by_the_wrong_version_is_refused() {
    // A daemon from before emptied files reads version 1 and ignores what
    // it doesn't know, so a version 1 list naming them would release with
    // them whole there; and a version 2 list naming none is a list gone
    // wrong, not one with nothing to empty.
    let running = Running::releasing("asks-fence-wrong", &[LISTED]);
    let bash = stored_bash();
    let argv = saying(&bash);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let mut unnamed: serde_json::Value = serde_json::from_str(FENCE_LIST).unwrap();
    unnamed.as_object_mut().unwrap().remove("emptied");
    let cases = [
        (
            "3223456789abcdef0123456789abcdef",
            FENCE_LIST.replace("\"version\": 2", "\"version\": 1"),
            "names emptied files at version 1",
        ),
        (
            "4223456789abcdef0123456789abcdef",
            unnamed.to_string(),
            "names no emptied files at version 2",
        ),
    ];
    for (id, list, told) in cases {
        std::fs::write(running.fence_list(), list).unwrap();
        put_up(&running, id, LISTED, &argv);
        let answered = answer(&running, id);
        assert_eq!(answered["why"], UNREAD, "the answer: {answered}");
        let logged = running.logged();
        assert!(
            logged.contains(told),
            "the journal doesn't say the list {told}: {logged}"
        );
    }
    assert!(!released(&running), "the manager was asked to release");
}

#[test]
fn a_released_command_is_kept_from_the_machines_own_rows_beside_the_lists() {
    // What only one machine holds can't be named in a list published for
    // every machine, so the machine names it in its own settings: here a
    // folder, a file, one the list names too and one that isn't there.
    let running = Running::releasing_hiding(
        "asks-own-rows",
        &[LISTED],
        &[".own-folder/", ".own-file", ".secret-file", ".own-absent/"],
    );
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".own-folder")).unwrap();
    std::fs::write(home.join(".own-folder/inside"), "a key").unwrap();
    std::fs::write(home.join(".own-file"), "a token").unwrap();
    let args = released_beside(&running, "5223456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(home).unwrap();
    let (tmpfs, again) = (Path::new("--tmpfs"), Path::new("--remount-ro"));
    let folder = home.join(".own-folder");
    holds(&args, &[tmpfs, &folder, again, &folder]);
    let null = Path::new("/dev/null");
    holds(
        &args,
        &[Path::new("--ro-bind"), null, &home.join(".own-file")],
    );
    // What the list names is hidden as before, the row both name among
    // it, and a row whose place isn't there is passed by, the journal
    // saying so of that row alone once the others' places were made.
    let logged = running.logged();
    let last = logged
        .lines()
        .rfind(|line| line.contains("these name nothing that is there"));
    assert_eq!(
        last,
        Some(
            format!(
                "<4>passwords: of {SETTING}'s rows, these name nothing that is there, so \
                 nothing is kept from a command by them; mend one that was mistyped: \
                 [\".own-absent/\"]"
            )
            .as_str()
        ),
        "the journal's last line on rows whose place isn't there: {logged}"
    );
    let listed = home.join(".secret-folder");
    holds(&args, &[tmpfs, &listed, again, &listed]);
    holds(
        &args,
        &[Path::new("--ro-bind"), null, &home.join(".secret-file")],
    );
    assert!(
        found(&args, &[&home.join(".own-absent")]).is_none(),
        "bubblewrap was given a row whose place isn't there: {args:?}"
    );
}

/// Why an ask is refused while `row` is the first of two rows the machine
/// hides of its own that are no path under home, to its end: it names
/// the row and its setting, since the journal names them only as the
/// daemon starts, which may be days before; the settings are the
/// machine's, so no ask mends one, and it names who hears of it.
fn mishidden(row: &str) -> String {
    format!(
        "this machine's own hidden row {row:?} ({SETTING}) is no path under home, the first \
         of 2 such rows, and no ask mends it; tell your orchestrator, as a finding"
    )
}

/// The setting a machine's own rows come from, which the journal names.
const SETTING: &str = "jitsusama.passwords.alsoHidden";

#[test]
fn a_row_of_the_machines_own_that_is_no_path_under_home_refuses_every_ask() {
    // Joined to home, such a row hides another place than the one meant,
    // or none, and the command would run with the place meant whole: an
    // absolute path takes home's place, `..` climbs out of it, a folder
    // with no name is home itself, `~` and `$` are read as home by a
    // shell alone, and a `.` or a doubled stroke was more likely mistyped
    // than meant. The refusal names the case's own row, the first of the
    // two that are wrong, so it can't be refused for the other alone, and
    // the journal names every such row as the daemon starts, by the
    // setting it came from, the one after the first among them.
    let bash = stored_bash();
    let argv = saying(&bash);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let cases = [
        ("asks-own-absolute", "/etc/passwd"),
        ("asks-own-climbing", ".local/../../outside/"),
        ("asks-own-home", "/"),
        ("asks-own-unnamed", ""),
        ("asks-own-dotted", "./.own-file"),
        ("asks-own-tilde", "~/.own-file"),
        ("asks-own-dollar", "$HOME/.own-file"),
        ("asks-own-dot-last", ".own-folder/."),
        ("asks-own-dot-within", ".own/./file"),
        ("asks-own-doubled", ".own//file"),
    ];
    for (test, row) in cases {
        let running = Running::releasing_hiding(test, &[LISTED], &[".own-file", row, "/another"]);
        let id = "6223456789abcdef0123456789abcdef";
        put_up(&running, id, LISTED, &argv);
        let answered = answer(&running, id);
        assert_eq!(
            answered["state"], "refused",
            "the answer over {row:?}: {answered}"
        );
        assert_eq!(
            answered["why"],
            mishidden(row),
            "the answer over {row:?}: {answered}"
        );
        let logged = running.logged();
        for row in [row, "/another"] {
            let said = format!("{SETTING}'s row {row:?} is no path under home");
            assert!(
                logged.contains(&said),
                "the journal doesn't name the row {row:?} by its setting: {logged}"
            );
        }
        assert!(
            !logged.contains("row \".own-file\" is no path"),
            "the journal names a row that is a path under home: {logged}"
        );
        assert!(
            !logged.contains("hiding this machine's own rows"),
            "the journal says rows are hidden by while {row:?} refuses every ask: {logged}"
        );
        assert!(
            !released(&running),
            "the manager was asked to release over {row:?}"
        );
    }
}

#[test]
fn a_row_that_is_no_path_alone_is_named_with_no_count_of_others() {
    // One mistyped row is what a machine most often has: its refusal
    // counts no others.
    let running =
        Running::releasing_hiding("asks-own-single", &[LISTED], &[".own-file", "/etc/passwd"]);
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let id = "6323456789abcdef0123456789abcdef";
    put_up(&running, id, LISTED, &argv);
    let answered = answer(&running, id);
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (
            Some("refused"),
            Some(
                format!(
                    "this machine's own hidden row \"/etc/passwd\" ({SETTING}) is no path under \
                     home, and no ask mends it; tell your orchestrator, as a finding"
                )
                .as_str()
            )
        ),
        "the answer over the one row that is no path: {answered}"
    );
}
