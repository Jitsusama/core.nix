//! The cases of the work named for a session: whose landings leave the
//! count of landings in a row, how their run is said, what file names
//! the work, and what an hour told of no file says.

use std::fs;

use super::super::tests::{HOUR, TEN, all, landing, mesh, note, put};
use super::super::{UNSAID, told, unread_alone};
use super::*;
use crate::mesh::Mesh;

/// The work `named` names, each a session's address and its words.
fn work(named: &[(&str, &str)]) -> Named {
    Named(
        named
            .iter()
            .map(|&(session, work)| (session.to_owned(), work.to_owned()))
            .collect(),
    )
}

/// Four in a row by NAMED01 that gave him nothing, three by WRITER1 and
/// one by OTHER1, in the order they landed.
fn landed() -> Vec<Landing> {
    vec![
        landing(1, "NAMED01", "core.nix#1", None),
        landing(2, "WRITER1", "core.nix#2", None),
        landing(3, "NAMED01", "core.nix#3", None),
        landing(4, "WRITER1", "harness#4", None),
        landing(5, "NAMED01", "core.nix#5", None),
        landing(6, "OTHER1", "core.nix#6", None),
        landing(7, "WRITER1", "core.nix#7", None),
        landing(8, "NAMED01", "mycelium#8", None),
    ]
}

// The count of landings in a row asked the orchestrator to steer a
// session whose many landings were one piece of work asked of it.
#[test]
fn a_session_on_named_work_leaves_the_count_and_its_run_is_said_with_the_work() {
    let named = work(&[("NAMED01", "the words split")]);
    let (on, rest) = named.split(&landed());
    let held = super::super::in_a_row(&rest, "ORCH01");
    assert_eq!(
        (held.now, &held.behind),
        (
            3.0,
            &vec!["3 in a row by WRITER1: core.nix#7, harness#4, core.nix#2".to_owned()]
        ),
        "a session on named work was counted with the others, or one with none named \
         wasn't"
    );
    let said = in_a_row(&on, "ORCH01", &named);
    assert_eq!(
        (
            said.key.as_str(),
            said.class,
            said.now,
            said.target,
            said.owner.as_str(),
            &said.behind
        ),
        (
            KEY,
            Class::Ship,
            4.0,
            None,
            "ORCH01",
            &vec![
                "4 in a row by NAMED01, on the words split: mycelium#8, core.nix#5, \
                 core.nix#3 and 1 more"
                    .to_owned()
            ]
        ),
        "the run of a session on named work wasn't said apart, never judged, with its \
         length, the work's name and its changes"
    );
    // With none named, every session is counted and nothing is said apart.
    let none = Named::default();
    let (on, rest) = none.split(&landed());
    let (held, said) = (
        super::super::in_a_row(&rest, "ORCH01"),
        in_a_row(&on, "ORCH01", &none),
    );
    assert_eq!(
        (held.now, held.behind.len(), said.now, said.behind.len()),
        (4.0, 2, 0.0, 0),
        "with no work named a session left the count, or a run was said apart"
    );
}

// Every session named is said each hour with its own work's words:
// those with a run the longest first, whatever its length, then those
// with none. A name left in after its work ended was out of sight until
// its session's run passed the bound.
#[test]
fn each_session_named_is_said_with_its_own_work_whatever_its_run() {
    let named = work(&[
        ("IDLE01", "a rename"),
        ("NAMED01", "the words split"),
        ("OTHER1", "a page"),
    ]);
    let (on, rest) = named.split(&landed());
    let others: Vec<&str> = rest.iter().map(|landing| landing.by.as_str()).collect();
    let said = in_a_row(&on, "ORCH01", &named);
    assert_eq!(
        (others, said.now, said.target, said.behind),
        (
            vec!["WRITER1"; 3],
            4.0,
            None,
            vec![
                "4 in a row by NAMED01, on the words split: mycelium#8, core.nix#5, \
                 core.nix#3 and 1 more"
                    .to_owned(),
                "1 in a row by OTHER1, on a page: core.nix#6".to_owned(),
                "none in a row by IDLE01, on a rename".to_owned(),
            ]
        ),
        "a session named wasn't said with its own work, a run within the bound or a \
         session with none went unsaid, or one with none named left the count"
    );
}

// A landing is a named session's by whom its note names, not by who
// sent the note, as every landing is: a merger says whose a change was.
// So a note another session words as the named session's lays its
// landing to the named work, where it is seen and asks nobody. This
// holds what is so, which the module's words say; it isn't a wish.
#[test]
fn a_landing_is_on_named_work_by_whom_its_note_names_whoever_sent_it() {
    let worded = "NAMED01 landed core.nix#9. For the person: none.";
    let landed = all([note(1, "OTHER1", worded)]);
    let named = work(&[("NAMED01", "the words split")]);
    let (on, rest) = named.split(&landed);
    assert_eq!(
        (on, rest),
        (vec![landing(1, "NAMED01", "core.nix#9", None)], Vec::new()),
        "a landing another session's note words as a named session's wasn't laid to \
         the named work"
    );
}

/// A mesh on disk under `root` where WRITER1 landed three in a row that
/// gave him nothing, and when to read it, in seconds.
fn three_in_a_row(root: &std::path::Path) -> (Mesh, i64) {
    for nth in 1..=3 {
        let said = mesh("WRITER1", &format!("core.nix#{nth}"), Some("none"), false);
        put(root, "2026-12-06", TEN + nth * HOUR, "WRITER1", &said);
    }
    let there = Mesh {
        root: root.to_owned(),
    };
    (there, (TEN + 4 * HOUR) / 1000)
}

// The hour reads the file its unit names under CADENCE_NAMED_WORK and
// no other name: told of it there, the session named leaves his rule.
// An hour told of none is one run by hand, which names no work: a look
// counts every session and says, on the line of named work, that it was
// handed none; one that sends leaves his rule unjudged too, since it
// would file the ask the timer's hour passes over.
#[test]
fn an_hour_reads_the_named_work_its_unit_names_and_one_told_of_none_says_so() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let (there, now) = three_in_a_row(dir.path());
    let file = dir.path().join("named.json");
    fs::write(&file, r#"{"WRITER1": "a page of rooms"}"#)
        .expect("the file of named work couldn't be written");
    let file = file.to_string_lossy().into_owned();
    let named = |name: &str| (name == "CADENCE_NAMED_WORK").then(|| file.clone());
    let [ruled, _, on_named] = told(&there, now, "OWNER", true, named);
    assert_eq!(
        (ruled.now, ruled.target, on_named.now, on_named.behind),
        (
            0.0,
            Some(2.0),
            3.0,
            vec![
                "3 in a row by WRITER1, on a page of rooms: core.nix#3, core.nix#2, core.nix#1"
                    .to_owned()
            ]
        ),
        "the hour didn't read the named work from the file its unit names"
    );
    let unread = |m: &Measure| {
        m.says
            .ends_with(" (unread: this hour was handed no named work)")
    };
    let [looked, passed, on_named] = told(&there, now, "OWNER", false, |_| None);
    assert_eq!(
        (looked.now, looked.target, unread(&looked)),
        (3.0, Some(2.0), false),
        "a look handed no named work didn't count every session under his rule"
    );
    assert!(
        unread(&on_named) && unread_alone(&on_named) && on_named.behind.is_empty(),
        "a look handed no named work didn't say so on the line of named work: {}",
        on_named.says
    );
    assert!(
        passed.key == UNSAID && !unread(&passed),
        "the landings that didn't say were left unread by an hour handed no named work"
    );
    let [sent, _, _] = told(&there, now, "OWNER", true, |_| None);
    assert_eq!(
        (sent.now, sent.target, unread(&sent)),
        (3.0, None, true),
        "an hour that sends, handed no named work, judged his rule: it would ask the \
         orchestrator to steer a session the timer's hour passes over"
    );
}

// A file that names the work is read as the account's config writes it,
// and one that can't be read names none, so no torn file lets every
// session out of the count.
#[test]
fn the_named_work_is_read_from_its_file_and_a_file_unread_names_none() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let at = |name: &str, text: &str| {
        let path = dir.path().join(name);
        fs::write(&path, text).expect("the file of named work couldn't be written");
        path.to_string_lossy().into_owned()
    };
    let written = at(
        "named.json",
        r#"{"NAMED01": "  the words split ", "BLANK01": "  ", "LINES01": "a\nb"}"#,
    );
    assert_eq!(
        Named::read(Some(&written)),
        work(&[("NAMED01", "the words split")]),
        "the work wasn't read from its file without the blanks round its words, or \
         words that are blank or hold a line's end named a piece"
    );
    let gone = dir
        .path()
        .join("nowhere.json")
        .to_string_lossy()
        .into_owned();
    let (list, torn) = (at("list.json", "[]"), at("torn.json", r#"{"NAMED01": "#));
    for (told, why) in [
        (None, "an hour told of no file"),
        (Some(""), "an hour told of an empty path"),
        (Some(gone.as_str()), "a file that isn't there"),
        (Some(list.as_str()), "a file that holds a list"),
        (Some(torn.as_str()), "a torn file"),
    ] {
        assert_eq!(Named::read(told), Named::default(), "{why} named some work");
    }
}
