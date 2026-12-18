//! The cases of an act that hands its asker a file (`hands`): the
//! row read as an act that does, the folder a run is given and what
//! takes it away, the line a run names its file on, whether the file
//! lies there as named, and the words such an act is refused in.

use std::fs;
use std::os::unix::fs::{MetadataExt as _, symlink};

use serde_json::json;

use super::handed::{Last, Left, Named};
use super::tests::{declarers, declaring};
use super::{TELLS, asked, unhanded};
use crate::bulk::lines::sum_of;

#[test]
fn a_row_that_says_it_hands_a_file_is_read_as_an_act_that_does() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({
            "bundles": {"runs": ["/bin/true"], "hands": true},
            "answers": {"runs": ["/bin/true"]},
            "says-no": {"runs": ["/bin/true"], "hands": false},
            "says-yes": {"runs": ["/bin/true"], "hands": "yes"},
        }),
    );
    let hands =
        |name: &str| asked(&file, name, &declarers(), "kestrel").map(|act| (act.runs, act.hands));
    let words = vec!["/bin/true".to_owned()];
    assert_eq!(
        hands("bundles"),
        Ok((words.clone(), true)),
        "a row that says it hands a file is no act, or one that hands none"
    );
    assert_eq!(
        [hands("answers"), hands("says-no")],
        [Ok((words.clone(), false)), Ok((words, false))],
        "a row that leaves the key out, or says it doesn't, hands a file"
    );
    assert!(
        hands("says-yes").is_err(),
        "a row whose `hands` is no true or false is read as an act"
    );
}

#[test]
fn a_runs_folder_is_the_accounts_alone_and_goes_with_all_in_it_once_let_go() {
    let state = tempfile::tempdir().expect("a node's state");

    let (first, second) = (Left::under(state.path()), Left::under(state.path()));

    let (first, second) = (first.expect("a folder"), second.expect("another"));
    assert_ne!(first.path(), second.path(), "two runs share a folder");
    let held = first.path().metadata().expect("the folder is there");
    assert_eq!(
        (held.is_dir(), held.mode() & 0o777),
        (true, 0o700),
        "a run's folder is another account's to read or write"
    );
    assert!(
        first.path().starts_with(state.path().join("handed")),
        "a run's folder lies elsewhere than under the node's own state"
    );
    fs::write(first.path().join("0a.bundle"), b"left").expect("a run leaves a file");
    let (was, stays) = (first.path().to_owned(), second.path().to_owned());

    drop(first);

    assert!(!was.exists(), "a folder let go stays, with what lay in it");
    assert!(stays.exists(), "another run's folder went with it");
}

// A node that ended with no time to take its runs' folders away
// leaves them, each with a file that may be large: the next run's
// folder is made only once they are gone, and no folder a run of
// this node still holds goes with them.
#[test]
fn what_a_node_that_ended_left_is_taken_away_as_the_next_runs_folder_is_made() {
    let state = tempfile::tempdir().expect("a node's state");
    let held = Left::under(state.path()).expect("a folder a run holds");
    let left = state.path().join("handed").join("4711.0");
    fs::create_dir_all(&left).expect("a folder an ended node left");
    fs::write(left.join("0a.bundle"), b"left").expect("and its file");
    let elsewhere = tempfile::tempdir().expect("a folder of somebody else's");
    fs::write(elsewhere.path().join("kept"), b"kept").expect("a file there");
    let linked = state.path().join("handed").join("4711.1");
    symlink(elsewhere.path(), &linked).expect("a link an ended node's run left");

    let next = Left::under(state.path()).expect("the next run's folder");

    assert!(!left.exists(), "a folder an ended node left stays");
    assert!(
        !linked.exists() && elsewhere.path().join("kept").exists(),
        "a link left there stays, or what it leads to went with it"
    );
    assert!(
        held.path().exists() && next.path().exists(),
        "a folder a run still holds went with what an ended node left"
    );
}

#[test]
fn the_last_line_a_run_writes_that_holds_anything_names_the_file_it_hands() {
    let sum = sum_of(b"a bundle");
    let named = Named {
        file: "0a1b2c3d.bundle".to_owned(),
        bytes: 8,
        sha256: sum.clone(),
    };
    let line = format!(
        "{{\"file\":\"0a1b2c3d.bundle\",\"bytes\":8,\"sha256\":\"{sum}\",\"commit\":\"0a1b2c3d\"}}"
    );
    let last = |pieces: &[&str]| {
        let mut last = Last::default();
        for piece in pieces {
            last.heard(piece.as_bytes());
        }
        Named::read(&last.line())
    };

    assert_eq!(
        last(&["fetching\n", &line, "\n"]),
        Some(named.clone()),
        "the last line of what a run wrote, a key it knows nothing of read past, names no file"
    );
    assert_eq!(
        last(&["fetching\n", &line[..20], &line[20..]]),
        Some(named.clone()),
        "a last line written in two pieces and ended by no newline names no file"
    );
    assert_eq!(
        last(&[&line, "\n\n\n"]),
        Some(named),
        "lines that hold nothing after the last that does hide it"
    );
    assert_eq!(
        last(&[&line, "\ndone\n"]),
        None,
        "a line before the last names the file"
    );
    assert_eq!(last(&[]), None, "a run that wrote nothing names a file");
    let long = format!("{{\"file\":\"0a.bundle\",\"bytes\":8,\"sha256\":\"{sum}\",\"more\":\"");
    let filled = "m".repeat(1024 - long.len() - 2 + 1);
    assert_eq!(
        last(&[&long, &filled, "\"}\n"]),
        None,
        "a last line of 1025 bytes names a file"
    );
    for (why, unshaped) in [
        (
            "climbs out of its folder",
            line.replace("0a1b2c3d", "../0a"),
        ),
        (
            "is 65 bytes",
            line.replace("0a1b2c3d.bundle", &"n".repeat(65)),
        ),
        ("has a sum that is none", line.replace(&sum, "0a1b")),
        ("says its bytes in words", line.replace(":8,", ":\"8\",")),
        ("names no file", line.replace("\"file\"", "\"name\"")),
    ] {
        assert_eq!(last(&[&unshaped]), None, "a line whose file {why} names it");
    }
}

#[test]
fn a_file_lies_as_named_only_as_a_plain_file_of_one_name_those_bytes_and_that_sum() {
    let folder = tempfile::tempdir().expect("a run's folder");
    let named = |file: &str, held: &[u8]| Named {
        file: file.to_owned(),
        bytes: held.len() as u64,
        sha256: sum_of(held),
    };
    fs::write(folder.path().join("0a.bundle"), b"a bundle").expect("the file");
    let lies = |named: &Named| named.lies(folder.path());

    assert_eq!(
        lies(&named("0a.bundle", b"a bundle")),
        Ok(()),
        "a plain file of the bytes and the sum its line says doesn't lie as named"
    );
    assert_eq!(
        lies(&named("0b.bundle", b"a bundle")),
        Err("the folder of its run holds no such file".to_owned()),
    );
    assert_eq!(
        lies(&named("0a.bundle", b"a bundle and more")),
        Err("it holds 8 bytes where the act's line says 17".to_owned()),
    );
    assert_eq!(
        lies(&named("0a.bundle", b"A bundle")),
        Err("it hashes to another sum than the act's line says".to_owned()),
    );
    fs::hard_link(
        folder.path().join("0a.bundle"),
        folder.path().join("0c.bundle"),
    )
    .expect("a second name");
    assert_eq!(
        lies(&named("0c.bundle", b"a bundle")),
        Err("it bears another name as well".to_owned()),
        "a file of two names, which may be one its machine never meant to send, lies as named"
    );
    let elsewhere = tempfile::tempdir().expect("a folder of somebody else's");
    fs::write(elsewhere.path().join("kept"), b"a bundle").expect("a file there");
    symlink(
        elsewhere.path().join("kept"),
        folder.path().join("0d.bundle"),
    )
    .expect("a link");
    fs::create_dir(folder.path().join("0e.bundle")).expect("a folder");
    for file in ["0d.bundle", "0e.bundle"] {
        assert_eq!(
            lies(&named(file, b"a bundle")),
            Err("it is no plain file".to_owned()),
            "{file}, which is a link or a folder, lies as a file named"
        );
    }
}

// Each opens with the machine that refuses. What another ask mends
// ends on that ask and is one line under 240 characters at a
// machine's name of 34 letters and an act's of 24; what no ask
// mends says what would, whose that is, and who is told.
#[test]
fn an_act_that_hands_a_file_is_refused_machine_first_ending_on_what_works() {
    let (machine, act) = ("m".repeat(34), "a".repeat(24));
    let other = "o".repeat(34);
    let an_ask_mends = [
        unhanded::asked_here(&machine, &act),
        unhanded::handed_on(&machine, &act, &other),
        unhanded::no_hypha(&machine, &act, &other),
    ];
    for words in &an_ask_mends {
        assert!(
            words.len() < 240 && words.contains(". Ask it from a session "),
            "{} characters, or it ends on no ask: {words}",
            words.len()
        );
    }
    let no_ask_mends = [
        unhanded::no_stream(&machine, &act, &other),
        unhanded::lands_none(&machine, &act, &other),
        unhanded::no_folder(&machine, &act, "Permission denied (os error 13)"),
        unhanded::unnamed(&machine, &act),
        unhanded::unlike(
            &machine,
            &act,
            "0a.bundle",
            "the folder of its run holds no such file",
        ),
    ];
    for words in &no_ask_mends {
        assert!(
            words.contains("What mends it is ") && words.ends_with(TELLS),
            "it says nothing of what mends it, or who is told: {words}"
        );
    }
    for words in an_ask_mends.iter().chain(&no_ask_mends) {
        assert!(
            words.starts_with(&machine) && !words.contains('\n'),
            "it opens with another word than its machine, or is two lines: {words}"
        );
    }
    assert_eq!(
        unhanded::asked_here("skiff", "bundle-a-commit"),
        "skiff hands bundle-a-commit's file to the machine that asked, and this ask was \
         made on skiff itself. Ask it from a session on another machine"
    );
}
