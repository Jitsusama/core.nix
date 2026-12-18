//! A hold is named a start only where its holder begins each start
//! as the node's own are begun: the node reads the holder's own
//! words, those before its `--`, and names none for a holder told no
//! launcher (`--within`) or no login shell (`--login`), as a hand's
//! `holds add` begins one, nor for one whose words it can't read.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::reads::{client_of, worker_below};
use crate::node::tests::P4242;

/// A holder's words as a node begins a hold of the agent fence: the
/// launcher apart from the command, and the login shell asked for.
pub(in crate::node::worker::tests) const AS_THE_NODE_BEGINS: [&str; 16] = [
    "mycelium",
    "--realm",
    "work",
    "holder",
    "--id",
    "5e551011",
    "--folder",
    "/home/worker",
    "--login",
    "--kit",
    "/kit",
    "--exactly",
    "--within",
    r#"["/launcher","--"]"#,
    "--",
    "pi",
];

/// Says, in `dir`'s stand-in for `/proc`, that this process, which
/// each hold's record there names as its holder, was started with
/// `words`.
pub(in crate::node::worker::tests) fn begun_with(dir: &Path, words: &[&str]) {
    let pid = std::process::id().to_string();
    let line: String = words.iter().flat_map(|word| [*word, "\0"]).collect();
    fs::write(dir.join("proc").join(pid).join("cmdline"), line)
        .expect("the holder's words are written");
}

/// What the node of a machine laid under `dir` answers the session of
/// its hold 5e551011, said the agent fence of, that names its own next
/// start at once, where that hold's holder was started with `words`,
/// or with words nobody can read where there are none; and whether
/// anything was written for the hold to start with.
async fn named_where_begun_with(words: Option<&[&str]>) -> (Value, bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    if let Some(words) = words {
        begun_with(dir.path(), words);
    } else {
        let pid = std::process::id().to_string();
        fs::remove_file(dir.path().join("proc").join(pid).join("cmdline"))
            .expect("the holder's words are said no more");
    }
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let ask = json!({"AgainOwn": {"command": ["pi", "--session", "01a2-ab"], "at_once": true}});
        let said = client_of(&machine).ask(&ask);
        let written = ["again", "wake"]
            .iter()
            .any(|file| held.join(format!("5e551011.{file}")).exists());
        (said, written)
    })
    .await
    .expect("the worker's run")
}

// A hand begins a hold with the launcher's words inside its command,
// so its holder is told neither a launcher nor the login shell, and
// root says the agent fence of it. Named the bare `pi --session ID`,
// such a holder runs it as it stands, as the node's own account,
// where nothing by that name need be found: a session that quits to
// follow a laid harness then never comes back. The words are such a
// holder's own, as read on its machine.
#[tokio::test]
async fn a_hold_a_hand_began_with_its_launcher_in_its_command_names_no_next_program() {
    let by_hand = [
        "mycelium",
        "--realm",
        "work",
        "holder",
        "--id",
        "5e551011",
        "--folder",
        "/trees/w-sprout/src",
        "--",
        "/launcher",
        "--",
        "bash",
        "-lic",
        "exec \"$@\"",
        "mycelium",
        "work",
        "/kit",
        "pi",
        "--session",
        "01a2-ab",
    ];
    let (said, written) = named_where_begun_with(Some(&by_hand)).await;
    assert!(said["Err"].is_string(), "it is named none: {said}");
    assert!(!written, "and nothing is written for it to start with");
}

// What stands after a holder's `--` is its command, which a hand or a
// sprout words as it likes: either word there tells the holder nothing.
#[tokio::test]
async fn a_launcher_or_a_login_shell_said_in_a_holds_command_is_none_of_its_holders() {
    let its_command = ["--", "sh", "--login", "--within", r#"["/launcher","--"]"#];
    let in_its_command = [&AS_THE_NODE_BEGINS[..8], &its_command[..]].concat();
    let (said, written) = named_where_begun_with(Some(&in_its_command)).await;
    assert!(said["Err"].is_string(), "it is named none: {said}");
    assert!(!written, "and nothing is written for it to start with");
}

// Within a launcher and through no login shell, a bare `pi` is looked
// for on the path the launcher leaves, where none need stand; through
// the login shell and within no launcher, it starts as the node's own
// account. Each is named none.
#[tokio::test]
async fn a_hold_told_only_one_of_its_launcher_and_the_login_shell_names_no_next_program() {
    let opens = ["mycelium", "--realm", "work", "holder", "--id", "5e551011"];
    let its_launcher = ["--within", r#"["/launcher","--"]"#, "--", "pi"];
    let the_login_shell = ["--login", "--kit", "/kit", "--", "pi"];
    for told in [&its_launcher[..], &the_login_shell[..]] {
        let words = [&opens[..], told].concat();
        let (said, written) = named_where_begun_with(Some(&words)).await;
        assert!(
            said["Err"].is_string(),
            "told {told:?} alone, it is named none: {said}"
        );
        assert!(!written, "and nothing is written for it to start with");
    }
}

/// The most bytes a refusal may be.
const REFUSAL_MOST: usize = 240;

/// The system's longest words of an error, in bytes, as an errno of
/// Linux is said with its number.
const ERROR_MOST: usize = 63;

// A holder whose words the node can't read may be either kind, and a
// quit asked on a start that can't be made is undone by nobody. The
// refusal ends in the system's own words of why, and is held to its
// bound at the longest those run.
#[tokio::test]
async fn a_hold_whose_holders_words_cant_be_read_names_no_next_program() {
    let (said, written) = named_where_begun_with(None).await;
    let why = said["Err"].as_str().expect("it is named none");
    assert!(!written, "and nothing is written for it to start with");
    let gone = std::io::Error::from_raw_os_error(2).to_string();
    assert!(why.ends_with(&gone), "it ends in the system's words: {why}");
    let longest = why.len() - gone.len() + ERROR_MOST;
    assert!(
        longest < REFUSAL_MOST,
        "with the longest of those it runs {longest} bytes: {why}"
    );
}

// A process's number is taken again once it ends, so the one a hold's
// record names as its holder may be another by now: only a holder of
// that very hold vouches for how its starts are begun.
#[tokio::test]
async fn a_process_that_is_no_holder_of_the_hold_vouches_for_no_start_of_it() {
    let mut another = AS_THE_NODE_BEGINS;
    another[5] = "b0b0d1ce";
    let mut no_holder = AS_THE_NODE_BEGINS;
    no_holder[3] = "holds";
    for words in [another, no_holder] {
        let (said, written) = named_where_begun_with(Some(&words)).await;
        assert!(
            said["Err"].is_string(),
            "begun with {words:?}, it is named none: {said}"
        );
        assert!(!written, "and nothing is written for it to start with");
    }
}
