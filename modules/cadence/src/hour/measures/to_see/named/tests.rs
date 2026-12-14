//! The cases of the work named for a session: whose landings leave the
//! count of landings in a row, how their run is said, and what file
//! names the work.

use std::fs;

use super::super::tests::landing;
use super::*;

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

#[test]
fn a_run_on_named_work_within_the_bound_is_counted_and_not_named() {
    let named = work(&[("NAMED01", "the words split"), ("OTHER1", "a page")]);
    let (on, _) = named.split(&landed()[..4]);
    let said = in_a_row(&on, "ORCH01", &named);
    assert_eq!(
        (said.now, said.target, &said.behind),
        (2.0, None, &Vec::new()),
        "a run of two on named work wasn't counted, or was named as one past the bound"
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
