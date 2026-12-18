//! What a reader of a machine's file is owed however the file came to
//! be written: a session the file says twice reads as its later word,
//! a file that is short or mostly past its week is written whole
//! without the sessions past theirs, a name that is no plain file is
//! written over, and the copy for a worker's sessions is laid whole
//! where it is behind and not at all where another may write.

use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::super::rows::tests::{settled, store};
use super::super::super::{Folders, GONE_KEPT, now};
use super::written::{cut_short, laid, relaid, said_by, said_in, terns, told_beside};

/// What the session `lane-new` says of itself at the step `step`.
fn at_step(step: &str) -> Value {
    let mut said = said_by("lane-new");
    said["step"] = step.into();
    said
}

/// The step each session `store` answers as gone says, by the
/// session's id: null of one that says none.
fn steps(store: &Folders) -> Vec<(String, Value)> {
    settled();
    let gone = store.let_go();
    gone.into_iter()
        .map(|one| (one.presence.session, one.presence.body["step"].clone()))
        .collect()
}

/// Lets `lane-new` go as one tern ran.
fn let_go(store: &Folders) {
    store
        .keep_gone("lane-new", "tern", said_by("lane-new"))
        .expect("kept among those gone");
}

// A file that says a session twice, as one a session was let go into
// twice at its end, is read by its later word: by the store, and by
// any reader that takes an object's later key.
#[test]
fn a_session_a_file_says_twice_reads_as_its_later_word() {
    let (_dir, store, claims) = store();
    let at = now();
    let first = json!({"at": at - 1, "presence": at_step("first")});
    let later = json!({"at": at, "presence": at_step("later")});
    let text = format!("{{\"lane-new\":{first},\n\"lane-new\":{later}}}");
    fs::write(terns(&claims), text).expect("a file laid by hand");
    assert_eq!(
        steps(&store),
        [("lane-new".to_owned(), json!("later"))],
        "the session is answered once, by its later word"
    );
    assert_eq!(
        said_in(&terns(&claims))["lane-new"]["at"],
        json!(at),
        "and a reader of the object takes the later too"
    );
}

// A session let go again, as one whose link dropped a moment and
// came back is, is answered once and by what it said last, however
// much its machine's file holds.
#[test]
fn a_session_let_go_twice_is_answered_once_by_what_it_said_last() {
    let (_dir, store, claims) = store();
    laid(&claims, 10, now());
    for step in ["first", "later"] {
        store
            .keep_gone("lane-new", "tern", at_step(step))
            .expect("kept among those gone");
    }
    let answered = steps(&store);
    assert_eq!(answered.len(), 11, "the ten and the one: {answered:?}");
    assert_eq!(
        answered.last(),
        Some(&("lane-new".to_owned(), json!("later"))),
        "the session let go twice is answered by what it said last"
    );
}

// A file keeps a session a week, and one that holds more of sessions
// past theirs than of sessions within it is written whole without
// them, so what a machine's file holds stays within twice its week.
#[test]
fn a_file_mostly_past_its_week_is_written_whole_without_those_sessions() {
    let (_dir, store, claims) = store();
    laid(&claims, 10, now() - GONE_KEPT - 1);
    let_go(&store);
    assert_eq!(
        said_in(&terns(&claims)).keys().collect::<Vec<_>>(),
        ["lane-new"],
        "the ten past their week went as one more was kept"
    );
}

// A file under a page costs its disk a page however it is written,
// so it is written whole each time: one session past its week among
// four goes as another is kept, few as they are.
#[test]
fn a_short_file_is_written_whole_without_a_session_past_its_week() {
    let (_dir, store, claims) = store();
    let mut kept = laid(&claims, 4, now());
    let first = kept.get_mut("lane-0000").expect("the first of the four");
    first["at"] = (now() - GONE_KEPT - 1).into();
    relaid(&claims, &kept);
    let_go(&store);
    assert_eq!(
        said_in(&terns(&claims)).keys().collect::<Vec<_>>(),
        ["lane-0001", "lane-0002", "lane-0003", "lane-new"],
        "the one past its week went as one more was kept"
    );
}

// A pipe at a machine's name holds whoever reads it for a writer, so
// it is never read: the session is kept in a file that takes its
// place, on a thread of its own so a pipe waited on fails the case
// rather than hanging it.
#[test]
fn a_name_that_is_no_plain_file_is_written_over_and_never_waited_on() {
    let (_dir, store, claims) = store();
    let file = terns(&claims);
    let piped = std::process::Command::new("mkfifo").arg(&file).status();
    assert!(
        piped.is_ok_and(|made| made.success()),
        "no pipe was made at tern's name"
    );
    let (ended, hears) = mpsc::channel();
    let apart = store.clone();
    std::thread::spawn(move || {
        ended.send(apart.keep_gone("lane-new", "tern", said_by("lane-new")))
    });
    let kept = hears.recv_timeout(Duration::from_secs(30));
    kept.expect("the pipe was waited on")
        .expect("kept among those gone");
    assert_eq!(
        said_in(&file).keys().collect::<Vec<_>>(),
        ["lane-new"],
        "a file took the pipe's place and holds the session"
    );
}

// The copy for a worker's sessions never ends torn where the claims'
// file doesn't: one that isn't level with it, as one cut short, is
// written whole.
#[test]
fn a_copy_behind_the_claims_is_laid_whole() {
    let (dir, store, claims) = store();
    let told = told_beside(dir.path(), &claims);
    let mut kept = laid(&claims, 10, now());
    fs::copy(terns(&claims), terns(&told)).expect("a copy is laid by hand");
    cut_short(&terns(&told));
    let_go(&store);
    let said = said_in(&terns(&told));
    let last = said.get("lane-new").cloned().expect("the one let go");
    kept.insert("lane-new".to_owned(), last);
    assert_eq!(said, kept, "the copy holds the ten and the one let go");
    assert_eq!(
        fs::read(terns(&told)).expect("the copy is read"),
        fs::read(terns(&claims)).expect("the claims' is read"),
        "the copy says other than the claims' file"
    );
}

// A folder another account may write in is written in by no road:
// what stands at a name there may be another's, so a copy there that
// is level with the claims' file takes no words at its end either.
#[test]
fn no_copy_is_laid_in_a_folder_another_account_may_write_in() {
    use std::os::unix::fs::PermissionsExt as _;
    let (dir, store, claims) = store();
    let told = told_beside(dir.path(), &claims);
    laid(&claims, 10, now());
    fs::copy(terns(&claims), terns(&told)).expect("a level copy is laid by hand");
    fs::set_permissions(&told, fs::Permissions::from_mode(0o770)).expect("its group may write");
    let stood = fs::read(terns(&told)).expect("the copy is read");
    let_go(&store);
    assert_eq!(
        fs::read(terns(&told)).expect("the copy is read"),
        stood,
        "the copy was written in a folder another account may write in"
    );
    assert_eq!(
        said_in(&terns(&claims)).len(),
        11,
        "and the session is kept in the claims all the same"
    );
}
