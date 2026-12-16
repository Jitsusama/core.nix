//! The sessions gone are kept between asks: a machine's file is
//! opened again only where its stamp moved, or where it was read too
//! soon after its last change to be sure of.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};

use super::super::super::rows::tests::{aged, asked, settled, store};
use super::super::super::{Folders, GONE, now};
use crate::store::LetGo;

/// Lets `session` go as one `machine` ran.
fn let_go(store: &Folders, session: &str, machine: &str) {
    let said = json!({"session": session, "addresses": [session.to_uppercase()]});
    store
        .keep_gone(session, machine, said)
        .expect("kept among those gone");
}

/// The ids of the sessions `gone` answers, in the order it answers
/// them.
fn sessions(gone: &[LetGo]) -> Vec<&str> {
    (gone.iter())
        .map(|one| one.presence.session.as_str())
        .collect()
}

/// What the first session `gone` answers said of itself, as kept.
fn first_said(gone: &[LetGo]) -> &Arc<Value> {
    let first = gone.first().expect("a session answered");
    &first.presence.body
}

// The measure this holds: a node read every machine's file whole at
// each ask, though none had moved. The answer comes by the files'
// names and, within one, by the sessions' ids.
#[test]
fn the_sessions_gone_are_opened_once_while_no_file_moves() {
    let (_dir, store, _claims) = store();
    let_go(&store, "lane-1", "tern");
    let_go(&store, "lane-2", "wren");
    let_go(&store, "lane-0", "wren");
    settled();
    let first = store.let_go();
    assert_eq!(
        sessions(&first),
        ["lane-1", "lane-0", "lane-2"],
        "each let go is answered, tern's file before wren's: {first:?}"
    );
    let opened = store.gone_opened();
    assert_eq!(opened, 2, "each machine's file is opened to answer them");
    for _ in 0..3 {
        let again = store.let_go();
        assert_eq!(
            sessions(&again),
            ["lane-1", "lane-0", "lane-2"],
            "an ask that opens nothing answers the same: {again:?}"
        );
    }
    assert_eq!(
        store.gone_opened(),
        opened,
        "an ask opened a file again though none had moved"
    );
}

// An ask hands out what is kept: a pointer to each presence, and no
// copy of what it says.
#[test]
fn an_ask_hands_each_presence_as_it_is_kept_and_copies_none() {
    let (_dir, store, _claims) = store();
    let_go(&store, "lane-1", "tern");
    settled();
    let (first, second) = (store.let_go(), store.let_go());
    assert_eq!(sessions(&first), ["lane-1"], "the one let go: {first:?}");
    assert_eq!(sessions(&second), ["lane-1"], "and again: {second:?}");
    assert!(
        Arc::ptr_eq(first_said(&first), first_said(&second)),
        "two asks with no file moved between them each read the presence anew"
    );
}

// A session let go rewrites its machine's file alone, so the ask
// after it opens that file and no other; and a file taken away is
// answered no more, with nothing opened for it.
#[test]
fn a_session_let_go_is_answered_by_the_next_ask_which_opens_its_machines_file_alone() {
    let (_dir, store, claims) = store();
    let_go(&store, "lane-1", "tern");
    let_go(&store, "lane-2", "wren");
    settled();
    let before = store.let_go();
    assert_eq!(
        sessions(&before),
        ["lane-1", "lane-2"],
        "the two let go so far: {before:?}"
    );
    let opened = store.gone_opened();

    let_go(&store, "lane-3", "wren");
    let next = store.let_go();
    assert_eq!(
        sessions(&next),
        ["lane-1", "lane-2", "lane-3"],
        "the one let go since is answered by the very next ask: {next:?}"
    );
    assert_eq!(
        store.gone_opened(),
        opened + 1,
        "wren's file moved and tern's didn't, so the one is opened again"
    );

    fs::remove_file(claims.join(format!("tern{GONE}"))).expect("taken away");
    let left = store.let_go();
    assert_eq!(
        sessions(&left),
        ["lane-2", "lane-3"],
        "tern's file is gone, so only wren's are answered: {left:?}"
    );
    assert_eq!(
        store.gone_opened(),
        opened + 1,
        "a file taken away is one to open no more, and wren's stood"
    );
}

// A link that runs apart from its node opens a store of its own over
// the same claims and lets sessions go there. Nothing it does reaches
// what this store keeps but the files, so the next ask here answers
// each: one in a file this store had read, and one in the first file
// of a machine it had none of.
#[test]
fn a_session_another_store_lets_go_is_answered_by_the_next_ask_here() {
    let (dir, store, claims) = store();
    let apart = Folders::open(&dir.path().join("mesh"), &claims).expect("a second store");
    let_go(&store, "lane-1", "tern");
    settled();
    let before = store.let_go();
    assert_eq!(sessions(&before), ["lane-1"], "the one let go: {before:?}");
    assert_eq!(store.gone_opened(), 1, "tern's file, once");

    // A name made in the tick the folder was last listed in would
    // leave its stamp as it was.
    aged(&claims);
    let_go(&apart, "lane-2", "tern");
    let_go(&apart, "lane-3", "wren");
    let next = store.let_go();
    assert_eq!(
        sessions(&next),
        ["lane-1", "lane-2", "lane-3"],
        "what the other store let go is answered by the very next ask: {next:?}"
    );
    let again = store.let_go();
    assert_eq!(
        sessions(&again),
        ["lane-1", "lane-2", "lane-3"],
        "and by the one after, from what is kept: {again:?}"
    );
    assert_eq!(
        store.gone_opened(),
        3,
        "tern's file again and wren's for the first time, and neither after"
    );
}

/// Has the file at `path` say it was last written at a whole second,
/// as a disk that keeps no part of one stamps it.
fn stamped_whole(path: &Path) {
    let whole = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    fs::File::open(path)
        .and_then(|file| file.set_modified(whole))
        .expect("its time set to a whole second");
}

/// Lets two sessions of tern's go, asking straight after each, `soon`
/// milliseconds on from its file's last change, and then twice
/// `later` milliseconds on from it. Each is answered by the ask
/// straight after it, which the file's stamp holds, a new file
/// having taken its name; what the time since its change decides is
/// the count: the file is opened at each ask that comes so soon, and
/// once more by the first that comes later. `stamped` is given the
/// file after each write.
fn each_let_go_is_answered_at_once(soon: i64, later: i64, stamped: impl Fn(&Path)) {
    let (_dir, store, claims) = store();
    let file = claims.join(format!("tern{GONE}"));
    let_go(&store, "lane-1", "tern");
    stamped(&file);
    asked(&[&file, &claims], soon);
    let first = store.let_go();
    assert_eq!(sessions(&first), ["lane-1"], "the one let go: {first:?}");

    let_go(&store, "lane-2", "tern");
    stamped(&file);
    asked(&[&file, &claims], soon);
    let next = store.let_go();
    assert_eq!(
        sessions(&next),
        ["lane-1", "lane-2"],
        "one let go is answered by the very next ask: {next:?}"
    );
    let again = store.let_go();
    assert_eq!(
        sessions(&again),
        ["lane-1", "lane-2"],
        "and by the one after: {again:?}"
    );
    assert_eq!(store.gone_opened(), 3, "at each ask while just written");

    asked(&[&file, &claims], later);
    for _ in 0..2 {
        let settled = store.let_go();
        assert_eq!(
            sessions(&settled),
            ["lane-1", "lane-2"],
            "both still, once the file has stood a while: {settled:?}"
        );
        assert_eq!(store.gone_opened(), 4, "and once when it no longer is");
    }
}

// Two writes inside one tick of the disk's clock may leave one stamp,
// so a file read that soon after its last change may not be what it
// now holds: it is opened at each ask until one reads it later.
#[test]
fn a_session_let_go_is_answered_at_once_by_a_file_read_in_the_tick_it_was_written_in() {
    each_let_go_is_answered_at_once(50, 200, |_| ());
}

// A disk that keeps whole seconds says no part of one, and may hold a
// second write for as long: such a file is taken as just written for
// two seconds.
#[test]
fn a_session_let_go_is_answered_at_once_by_a_file_stamped_in_whole_seconds() {
    each_let_go_is_answered_at_once(500, 2500, stamped_whole);
}

// A file that reads as no sessions, as one cut short, is kept as
// none by its stamp: it is opened once, and costs tern's file
// nothing.
#[test]
fn a_file_that_says_no_sessions_is_opened_once_and_costs_no_other_its_own() {
    let (_dir, store, claims) = store();
    let_go(&store, "lane-1", "tern");
    fs::write(claims.join(format!("gull{GONE}")), "{").expect("one cut short");
    settled();
    for _ in 0..3 {
        let gone = store.let_go();
        assert_eq!(sessions(&gone), ["lane-1"], "tern's alone: {gone:?}");
    }
    assert_eq!(
        store.gone_opened(),
        2,
        "the file cut short was opened at more than the first ask"
    );
}

// A presence the library's reader refuses, as a number past any it
// holds, is read as null by the crate's reader of a heard word: its
// session is answered so, and the file's other sessions as they are.
#[test]
fn a_presence_that_cant_be_read_costs_its_machines_file_no_other_session() {
    let (_dir, store, claims) = store();
    let at = now();
    let laid = format!(
        "{{\"lane-1\":{{\"at\":{at},\"presence\":1e999}},\
         \"lane-2\":{{\"at\":{at},\"presence\":{{\"session\":\"lane-2\"}}}}}}"
    );
    fs::write(claims.join(format!("tern{GONE}")), laid).expect("a file laid by hand");
    settled();
    let gone = store.let_go();
    assert_eq!(
        sessions(&gone),
        ["lane-1", "lane-2"],
        "both sessions of the file are answered: {gone:?}"
    );
    assert_eq!(
        **first_said(&gone),
        Value::Null,
        "the presence that can't be read is answered as null"
    );
}
