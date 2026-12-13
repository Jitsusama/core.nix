//! What a machine hides of its own beside the fence's list, as bubblewrap
//! is told it: each row by what is there, laid after all the list lays,
//! never under what is already made empty, and said in the journal as the
//! daemon starts and as what a row names comes or goes. That such a row
//! is hidden at all, and refused where it is no path, is fence.rs's; that
//! an ask is refused where its command could move one is steered.rs's.
//! Each ask here is made from a tree beside the home, since one made
//! above it is refused.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{LISTED, found, holds, released_beside, released_with};
use crate::common::Running;

/// A pipe at `path`, which is neither a file nor a folder.
pub(super) fn pipe(path: &Path) {
    let made = Command::new("mkfifo").arg(path).status();
    assert!(
        made.is_ok_and(|status| status.success()),
        "mkfifo made no pipe at {}",
        path.display()
    );
}

/// Every source bubblewrap was told to bind read-only over `over`, in
/// the order it was told them, the last being what the command reads.
fn bound_over(args: &[String], over: &Path) -> Vec<PathBuf> {
    args.windows(3)
        .filter(|window| window[0] == "--ro-bind" && Path::new(&window[2]) == over)
        .map(|window| PathBuf::from(&window[1]))
        .collect()
}

#[test]
fn a_row_of_the_machines_own_is_hidden_by_what_is_there() {
    // A row typed by hand for one machine names a folder with no stroke
    // after it, or a file with one, as easily as not, and a socket or a
    // pipe is no file: each hid nothing, and nothing said so.
    let running = Running::releasing_hiding(
        "asks-own-kinds",
        &[LISTED],
        &[".own-folder", ".own-file/", ".own-pipe"],
    );
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".own-folder")).unwrap();
    std::fs::write(home.join(".own-file"), "a token").unwrap();
    pipe(&home.join(".own-pipe"));
    let args = released_beside(&running, "7223456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(home).unwrap();
    let folder = home.join(".own-folder");
    holds(
        &args,
        &[
            Path::new("--tmpfs"),
            &folder,
            Path::new("--remount-ro"),
            &folder,
        ],
    );
    for named in [".own-file", ".own-pipe"] {
        assert_eq!(
            bound_over(&args, &home.join(named)),
            [Path::new("/dev/null")],
            "what was bound over {named}: {args:?}"
        );
    }
}

#[test]
fn a_row_under_what_is_already_made_empty_is_passed_by() {
    // bubblewrap can't make a place to mount on inside a folder it made
    // empty and read-only, so such a row failed every release after the
    // yes: one under a folder the list empties, under an earlier row of
    // the machine's own, and under ~/.ssh where the list keeps it not.
    // A folder beside one made empty, whose name only opens as its does,
    // is under nothing: passed by too, it was left whole and unsaid.
    let running = Running::releasing_hiding(
        "asks-own-nested",
        &[LISTED],
        &[
            ".secret-folder/inside",
            ".own-folder/",
            ".own-folder/inside",
            ".own-folder/deeper/",
            ".ssh/id_ed25519",
            ".own-folder-too/inside",
        ],
    );
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".own-folder/deeper")).unwrap();
    std::fs::write(home.join(".own-folder/inside"), "a key").unwrap();
    std::fs::create_dir_all(home.join(".own-folder-too")).unwrap();
    std::fs::write(home.join(".own-folder-too/inside"), "a key").unwrap();
    let args = released_beside(&running, "7323456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(home).unwrap();
    holds(&args, &[Path::new("--tmpfs"), &home.join(".own-folder")]);
    for named in [
        ".secret-folder/inside",
        ".own-folder/inside",
        ".own-folder/deeper",
        ".ssh/id_ed25519",
    ] {
        assert!(
            found(&args, &[&home.join(named)]).is_none(),
            "bubblewrap was told to mount on {named}, inside what it made empty: {args:?}"
        );
    }
    assert_eq!(
        bound_over(&args, &home.join(".own-folder-too/inside")),
        [Path::new("/dev/null")],
        "what was bound over a row beside the folder made empty: {args:?}"
    );
}

#[test]
fn a_row_the_list_binds_back_is_read_as_empty_after_it() {
    // The list keeps ~/.ssh's settings, binds a copy of npm's and other
    // settings over Docker's, each after its own rows, so a row of the
    // machine's own laid among those was bound over and read whole.
    let running = Running::releasing_hiding(
        "asks-own-bound-back",
        &[LISTED],
        &[".ssh/config", ".npmrc", ".docker/config.json"],
    );
    let args = released_beside(&running, "7423456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(running.folder.join("home")).unwrap();
    for named in [".ssh/config", ".npmrc", ".docker/config.json"] {
        let bound = bound_over(&args, &home.join(named));
        assert!(
            bound.len() == 2 && bound[0] != Path::new("/dev/null"),
            "the list bound nothing of its own over {named} first: {args:?}"
        );
        assert_eq!(
            bound[1],
            Path::new("/dev/null"),
            "what the command reads at {named} isn't empty: {args:?}"
        );
    }
    let ssh = home.join(".ssh");
    assert!(
        holds(
            &args,
            &[
                Path::new("--ro-bind"),
                Path::new("/dev/null"),
                &ssh.join("config")
            ]
        ) > holds(&args, &[Path::new("--remount-ro"), &ssh]),
        "~/.ssh's settings were made empty before ~/.ssh was laid: {args:?}"
    );
}

#[test]
fn a_row_naming_the_ssh_folder_whole_empties_it_after_the_list_bound_into_it() {
    let running = Running::releasing_hiding("asks-own-ssh", &[LISTED], &[".ssh/", ".ssh/config"]);
    let args = released_beside(&running, "7523456789abcdef0123456789abcdef");
    let ssh = std::fs::canonicalize(running.folder.join("home/.ssh")).unwrap();
    let emptied: Vec<usize> = args
        .windows(2)
        .enumerate()
        .filter(|(_, window)| window[0] == "--tmpfs" && Path::new(&window[1]) == ssh)
        .map(|(at, _)| at)
        .collect();
    let kept = holds(&args, &[&ssh.join("config"), &ssh.join("config")]);
    assert!(
        emptied.len() == 2 && emptied[1] > kept,
        "~/.ssh wasn't made empty again after its settings were bound back: {args:?}"
    );
    // Its settings lie under the folder just made empty, so are passed by.
    assert_eq!(
        bound_over(&args, &ssh.join("config")),
        [ssh.join("config")],
        "what was bound over ~/.ssh's settings: {args:?}"
    );
}

/// The journal's line naming the rows that name nothing, to its end.
fn nowhere(rows: &str) -> String {
    format!(
        "<4>passwords: of jitsusama.passwords.alsoHidden's rows, these name nothing that is \
         there, so nothing is kept from a command by them; mend one that was mistyped: {rows}"
    )
}

/// How many of the journal's lines so far hold `said`.
fn times(running: &Running, said: &str) -> usize {
    running
        .logged()
        .lines()
        .filter(|line| line.contains(said))
        .count()
}

#[test]
fn the_daemon_says_at_its_start_which_rows_of_its_own_name_something() {
    // Its rows are read once, as it starts, so the journal is what says
    // whether a row added since is in force yet: listed there without a
    // look, a mistyped row read as in force.
    let running = Running::releasing_hiding(
        "asks-own-said",
        &[LISTED],
        &[".ssh/", ".own-absent", ".secret-file"],
    );
    let absent = nowhere("[\".own-absent\"]");
    crate::common::until("the daemon to say its own rows", || {
        running.logged().contains(&absent)
    });
    let logged = running.logged();
    assert!(
        logged.contains(
            "<6>passwords: beside the fence's list, hiding this machine's own rows, 2 of 3: \
             [\".ssh/\", \".secret-file\"]"
        ),
        "the start doesn't say which rows name something, and how many of all: {logged}"
    );
    let none = Running::releasing("asks-own-unsaid", &[LISTED]);
    released_with(&none, "7623456789abcdef0123456789abcdef");
    let logged = none.logged();
    assert!(
        !logged.contains("this machine's own rows") && !logged.contains("alsoHidden"),
        "a daemon with no rows of its own spoke of them: {logged}"
    );
}

#[test]
fn a_row_that_names_nothing_is_said_only_as_that_changes() {
    // Said at every release, for every row a shared setting names that
    // one machine doesn't hold, the line taught its reader to pass by
    // the one that marks a mistyped row.
    let running =
        Running::releasing_hiding("asks-own-changes", &[LISTED], &[".own-absent", ".own-file"]);
    let home = running.folder.join("home");
    let both = nowhere("[\".own-absent\", \".own-file\"]");
    let one = nowhere("[\".own-absent\"]");
    let again = "<6>passwords: each of jitsusama.passwords.alsoHidden's rows names something \
                 that is there again";
    released_beside(&running, "7723456789abcdef0123456789abcdef");
    assert_eq!(
        (
            times(&running, &both),
            times(&running, "these name nothing")
        ),
        (1, 1),
        "a release over the rows the start named said them again, or the start said none: {}",
        running.logged()
    );
    std::fs::write(home.join(".own-file"), "a token").unwrap();
    released_beside(&running, "7823456789abcdef0123456789abcdef");
    released_beside(&running, "7923456789abcdef0123456789abcdef");
    assert_eq!(
        (times(&running, &one), times(&running, "these name nothing")),
        (1, 2),
        "one row's place coming wasn't said once, of the row still naming nothing: {}",
        running.logged()
    );
    std::fs::write(home.join(".own-absent"), "a token").unwrap();
    released_beside(&running, "7a23456789abcdef0123456789abcdef");
    released_beside(&running, "7b23456789abcdef0123456789abcdef");
    assert_eq!(
        (
            times(&running, again),
            times(&running, "these name nothing")
        ),
        (1, 2),
        "every row naming something again wasn't said once: {}",
        running.logged()
    );
}
