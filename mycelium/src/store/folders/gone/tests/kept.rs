//! The sessions gone are kept between asks: a machine's file is
//! opened again only where its stamp moved, or where it was read too
//! soon after its last change to be sure of. Each presence is kept
//! as the text of what it says, and read into the values it is only
//! by whoever asks for them, who alone holds that reading.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};

use super::super::super::rows::tests::{aged, asked, settled, store};
use super::super::super::{Folders, GONE, now};
use crate::store::{LetGo, Written};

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
    gone.iter().map(|one| one.session.as_str()).collect()
}

/// What the first session `gone` answers said of itself, as kept.
fn first_said(gone: &[LetGo]) -> &Written {
    &gone.first().expect("a session answered").written
}

/// Lays `sessions`, the words of tern's file between its braces, as
/// that file, long enough ago to be read once.
fn laid(claims: &Path, sessions: &str) {
    let file = claims.join(format!("tern{GONE}"));
    fs::write(file, format!("{{{sessions}}}")).expect("a file laid by hand");
    settled();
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

// An ask hands out what is kept: a pointer to the text of each
// presence, and no copy of what it says.
#[test]
fn an_ask_hands_each_presence_as_it_is_kept_and_copies_none() {
    let (_dir, store, _claims) = store();
    let_go(&store, "lane-1", "tern");
    settled();
    let (first, second) = (store.let_go(), store.let_go());
    assert_eq!(sessions(&first), ["lane-1"], "the one let go: {first:?}");
    assert_eq!(sessions(&second), ["lane-1"], "and again: {second:?}");
    assert!(
        first_said(&first).kept_as(first_said(&second)),
        "two asks with no file moved between them each copied the presence's text"
    );
}

// The measure this holds: a node kept each presence as the values it
// reads as, 92.5 MiB of them for 4,443 sessions whose files held
// 13.2 MB of text. So what a store keeps of a session gone is the
// text, and the values are whoever asked for them's own: an ask that
// reads a presence is handed one no other reading shares, and the
// store holds none of it.
#[test]
fn no_reading_of_a_presence_is_kept_between_asks() {
    let (_dir, store, _claims) = store();
    let_go(&store, "lane-1", "tern");
    settled();
    let gone = store.let_go();
    let one = gone.first().expect("the one let go");
    let before = Written::reads();
    let (read, again) = (one.presence(), one.presence());
    assert_eq!(
        Written::reads() - before,
        2,
        "each reading is made at its ask, and none is kept from the ask before"
    );
    assert_eq!(
        size_of::<Written>(),
        2 * size_of::<Arc<str>>(),
        "what is kept of a presence is its text and its pi's name, with room for no reading"
    );
    assert_eq!(
        *read.body,
        json!({"session": "lane-1", "addresses": ["LANE-1"]}),
        "a reading says what the session said of itself"
    );
    assert_eq!(read, again, "and so does the next");
    assert!(
        !Arc::ptr_eq(&read.body, &again.body),
        "two readings of one presence share their values, so something keeps them"
    );
    assert_eq!(
        Arc::strong_count(&read.body),
        1,
        "a reading is held by more than the one that asked for it"
    );
}

// A session gone is answered as one its machine ran, living no more.
#[test]
fn a_session_gone_reads_as_its_machines_and_living_no_more() {
    let (_dir, store, _claims) = store();
    let_go(&store, "lane-1", "tern");
    settled();
    let gone = store.let_go();
    let one = gone.first().expect("the one let go");
    assert_eq!(one.machine, "tern", "the machine whose file says it");
    let read = one.presence();
    assert_eq!(
        (read.session.as_str(), read.elsewhere.as_deref()),
        ("lane-1", Some("tern")),
        "read, it is that session, on that machine"
    );
    assert!(
        !read.lives && read.unreachable_since.is_none(),
        "and it lives no more, on a machine that was reached: {read:?}"
    );
}

// Kept as text, a presence is read back as the values its file said:
// by the crate's reader of a heard word, which takes a map of the
// name the library keeps to itself as the object it is, where the
// library's own reader of a value would take the text under it for
// the word. A number keeps every digit it was read with, and a key
// said twice its later word.
#[test]
fn a_presence_kept_as_text_is_read_back_as_its_file_said_it() {
    let (_dir, store, claims) = store();
    let at = now();
    let own = "$serde_json::private::RawValue";
    let third = 1.0_f64 / 3.0;
    // Two a reader of text that rounds its last digit, as the
    // library's does unless asked for `float_roundtrip`, reads as
    // their neighbours.
    let near: f64 = "51.248178375505404".parse().expect("a number");
    let tiny: f64 = "2.0030397744267762e-253".parse().expect("a number");
    // Deeper than a presence is said, and within the depth the
    // reader of a file takes.
    let deep = "[".repeat(120) + &"]".repeat(120);
    let deepest = (1..120).fold(json!([]), |inner, _| json!([inner]));
    let said = format!(
        r#"{{ "title" : "caf\u00e9 \"au\" lait",
            "spent":0.1, "small":-0.0, "far":1e300, "third":{third},
            "near":{near}, "tiny":{tiny:e}, "deep":{deep},
            "most":18446744073709551615, "least":-9223372036854775808,
            "twice":1, "twice":[null,true,{{}}],
            "held":{{"{own}":"[7]"}} }}"#
    );
    laid(
        &claims,
        &format!(
            r#""lane-1":{{"at":{at},"presence":{said}}},
            "lane-2":{{"at":{at},"presence":{{"{own}":"[7]"}}}}"#
        ),
    );
    let gone = store.let_go();
    let [first, second] = &gone[..] else {
        panic!("both sessions of the file are answered: {gone:?}");
    };
    let read = first.presence().body;
    assert_eq!(
        *read,
        json!({
            "title": "café \"au\" lait",
            "spent": 0.1, "small": -0.0, "far": 1e300, "third": third,
            "near": near, "tiny": tiny, "deep": deepest,
            "most": u64::MAX, "least": i64::MIN,
            "twice": [null, true, {}],
            "held": {own: "[7]"},
        }),
        "each word reads as the file said it"
    );
    assert_eq!(
        read["small"].as_f64().map(f64::to_bits),
        Some((-0.0_f64).to_bits()),
        "a nought below nought keeps its sign"
    );
    assert_eq!(
        *second.presence().body,
        json!({own: "[7]"}),
        "a presence that is such a map is the object it is"
    );
}

// The carries are judged by the id a session's pi names it by, which
// its presence says where it says one: kept beside the text, so who
// asks it of every session gone reads no presence for it.
#[test]
fn a_session_gone_is_named_by_its_pi_where_its_presence_says_so() {
    let (_dir, store, claims) = store();
    let at = now();
    laid(
        &claims,
        &format!(
            "\"lane-1\":{{\"at\":{at},\"presence\":{{\"session\":\"pi-1\"}}}},\
             \"lane-2\":{{\"at\":{at},\"presence\":{{\"title\":\"none said\"}}}},\
             \"lane-3\":{{\"at\":{at},\"presence\":{{\"session\":3}}}},\
             \"lane-4\":{{\"at\":{at},\"presence\":1e999}}"
        ),
    );
    let gone = store.let_go();
    let named: Vec<&str> = gone.iter().map(LetGo::pi_id).collect();
    assert_eq!(
        named,
        ["pi-1", "lane-2", "lane-3", "lane-4"],
        "by its pi's id where its presence says one in words, else by its own"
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
    laid(
        &claims,
        &format!(
            "\"lane-1\":{{\"at\":{at},\"presence\":1e999}},\
             \"lane-2\":{{\"at\":{at},\"presence\":{{\"session\":\"lane-2\"}}}}"
        ),
    );
    let gone = store.let_go();
    assert_eq!(
        sessions(&gone),
        ["lane-1", "lane-2"],
        "both sessions of the file are answered: {gone:?}"
    );
    assert_eq!(
        first_said(&gone).read(),
        Value::Null,
        "the presence that can't be read is answered as null"
    );
}
