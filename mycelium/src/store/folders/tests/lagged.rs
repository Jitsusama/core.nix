//! A far session's file is written whole as a word a peer acts on
//! moves, and no oftener than each five minutes for the words of
//! its run and of the work it shows, which the node's own store
//! holds unwritten meanwhile and reads in the file's place.
//!
//! The measure these hold: one home node wrote 716 far files whole
//! in under five minutes, 151 a minute, each staged and renamed in;
//! 75 in a hundred moved nothing but a stamp, a step, a usage, a
//! footer and the words of a run begun or ended. Each case is red
//! where every word that moved more than its `at` is written whole,
//! and the last says the count of an hour's words both ways.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::{Folders, MACHINE, PRESENCE_MOST, UNREACHABLE};
use super::{age, aged, store, time, write_over};
use crate::store::Store;

thread_local! {
    /// How far ahead of the clock the stores a case of this thread
    /// makes count how long a word has stood unwritten.
    static AHEAD: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// How far ahead of the clock a store on this thread counts how
/// long a word has stood unwritten: what its case last asked.
pub(in crate::store::folders) fn ahead() -> Duration {
    AHEAD.with(Cell::get)
}

/// Has each store on this thread count from here on as though
/// `seconds` had passed since its case began.
fn clock_on(seconds: u64) {
    AHEAD.with(|ahead| ahead.set(Duration::from_secs(seconds)));
}

/// The `at` of `seconds` past the hour the cases begin at.
fn at(seconds: i64) -> String {
    let hour = 1_796_727_600_i64;
    let at = jiff::Timestamp::from_second(hour.saturating_add(seconds));
    at.expect("a time").to_string()
}

/// What kestrel says of its session at `seconds`: idle and on a
/// hypha, with `words` over that.
fn says(seconds: i64, words: &Value) -> Value {
    let mut says = json!({
        "session": "there", "at": at(seconds), "quest": "QEST-1", "state": "idle",
    });
    if let (Some(says), Some(words)) = (says.as_object_mut(), words.as_object()) {
        says.extend(words.clone());
    }
    says
}

/// Keeps in `store` what kestrel says of its session at `seconds`,
/// with `words` ([`says`]).
fn put(store: &Folders, seconds: i64, words: &Value) {
    store
        .put_presence("there", "kestrel", &says(seconds, words))
        .expect("its machine's word of it is kept");
}

/// Says to `store`, as kestrel's link does each minute, that its
/// session still stands.
fn keep(store: &Folders) {
    store
        .keep_presence("there", "kestrel")
        .expect("its session is kept standing");
}

/// A store that holds kestrel's first word of its session, written,
/// with the clock of this thread's stores at the case's beginning.
fn begun() -> (tempfile::TempDir, Folders) {
    clock_on(0);
    let (dir, store) = store();
    put(&store, 0, &json!({}));
    (dir, store)
}

/// The session's file under `store`.
fn file(store: &Folders) -> PathBuf {
    store.presence().join("there.json")
}

/// The session's file as it stands: which file it is, and what it
/// holds.
fn written(store: &Folders) -> (u64, Value) {
    let body = fs::read(file(store)).expect("its file is there");
    let body: Value = serde_json::from_slice(&body).expect("a presence");
    let which = fs::metadata(file(store)).expect("its file is there");
    (which.ino(), body)
}

/// What `store` reads of the session, as a look, a link and the
/// share read it.
fn read(store: &Folders) -> Value {
    let all = store.presences();
    let one = all.iter().find(|one| one.session == "there");
    Value::clone(&one.expect("it is read").body)
}

/// The words `body` says among `state`, `step` and `at`.
fn run_of(body: &Value) -> (Value, Value, Value) {
    let word = |word: &str| body[word].clone();
    (word("state"), word("step"), word("at"))
}

// A session that wakes for a turn says it runs, a step, then that
// it is idle again: three files, where no program reads any of the
// three from the file. The word is held, the file's time says the
// session stands, and what reads through the store reads the state
// as said. A store opened over the folders again, as the node's
// next run is, reads what was written until kestrel says it again.
#[test]
fn a_far_run_under_a_later_stamp_is_read_as_said_and_left_unwritten() {
    let (dir, store) = begun();
    let first = written(&store);
    age(&file(&store));
    put(&store, 20, &json!({"state": "running", "step": "edit"}));
    assert_eq!(written(&store), first, "a run and its step aren't written");
    assert_ne!(
        time(&file(&store)),
        Some(aged()),
        "its file's time says it stands"
    );
    let said = (json!("running"), json!("edit"), json!(at(20)));
    assert_eq!(run_of(&read(&store)), said, "each is read as it was said");
    assert_eq!(read(&store)[MACHINE], json!("kestrel"), "as kestrel's");
    assert_eq!(read(&store)["quest"], json!("QEST-1"), "and whole");
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let again = Folders::open(&mesh, &claims).expect("the folders open again");
    let lay = (json!("idle"), Value::Null, json!(at(0)));
    assert_eq!(run_of(&read(&again)), lay, "the next run reads the file");
}

// The words ruled to stand behind, each moved by itself: a word
// gained and a word changed alike.
#[test]
fn each_word_of_a_run_and_of_the_work_shown_is_held_by_itself() {
    let moved = json!({
        "began": at(10),
        "busy": true,
        "carryLeaves": ["a leaf"],
        "changed": at(15),
        "code": {"harness": "a build"},
        "doing": "reading a file",
        "events": 3,
        "footer": {"context": "12%"},
        "landings": [{"what": "a merge"}],
        "load": {"now": {"calls": 2}},
        "mission": "one purpose",
        "questInfo": {"title": "a hypha"},
        "shares": ["QEST-1"],
        "since": at(12),
        "state": "running",
        "step": "edit",
        "stepDetail": "a file",
        "strip": {"now": "reading"},
        "title": "a session",
        "trees": ["a tree"],
        "usage": {"turns": 2},
        "waits": [{"on": "a job"}],
        "worksOn": "a hypha's work",
    });
    let moved = moved.as_object().expect("the words that moved");
    assert_eq!(moved.len(), 23, "each of the words ruled is tried");
    for (word, says) in moved {
        let (_dir, store) = begun();
        let first = written(&store);
        let alone: Value = [(word.clone(), says.clone())].into_iter().collect();
        put(&store, 20, &alone);
        assert_eq!(written(&store), first, "`{word}` alone isn't written");
        assert_eq!(read(&store)[word], *says, "and `{word}` is read as said");
    }
}

// What a message is routed by, what wakes or fences a session, the
// hypha it is on, what it asks of its person, its end, where a stub
// says it lives and what its link lays in it are read from the
// file by this machine's sessions, so each is on disk as it moves,
// with whatever was held of the run before it. So is a word no
// list names, as one a presence comes to say later is.
#[test]
fn each_word_a_peer_acts_on_is_written_as_it_moves_with_the_run_held_before_it() {
    let moved = json!({
        "addresses": ["THERE1"],
        "groups": ["#harness"],
        "stops": ["THERE2"],
        "wake": {"hold": "a"},
        "fence": "strict",
        "quest": "QEST-2",
        "wants": {"ask": "a yes"},
        "wanting": [{"ask": "a yes"}],
        "looks": [{"at": "a page"}],
        "person": {"left": true},
        "ended": at(30),
        "relayedFrom": "tern",
        "heldAs": "a-hold",
        "startedByAs": "THERE3",
        "toDos": [{"do": "a look"}],
        "heldAsks": [{"ask": "a yes"}],
        "refusesCarry": true,
        "aWordSaidLater": 1,
    });
    for (word, says) in moved.as_object().expect("the words that moved") {
        let (_dir, store) = begun();
        let first = written(&store);
        put(&store, 20, &json!({"step": "edit"}));
        assert_eq!(written(&store), first, "a step alone isn't written");
        let mut both = json!({"step": "edit"});
        both[word] = says.clone();
        put(&store, 40, &both);
        let (which, lies) = written(&store);
        assert_ne!(which, first.0, "`{word}` is written, as another file");
        let whole = (says.clone(), json!("edit"), json!(at(40)));
        assert_eq!(
            (lies[word].clone(), lies["step"].clone(), lies["at"].clone()),
            whole,
            "`{word}` as it moved, with the step held before it"
        );
    }
}

// Whether a session is parked is the one thing a session acts on
// among the words of a run, as read from the file: by it a far
// session counts as present, answers to its address and is live on
// its hypha. So a state that moves to parked or from it is written
// as it moves, with what was held before it, and one that moves
// among the rest is held.
#[test]
fn a_far_state_that_moves_to_parked_or_from_it_is_written_as_it_moves() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "busy", "step": "edit"}));
    assert_eq!(written(&store), first, "a run begun isn't written");
    put(&store, 40, &json!({"state": "parked", "step": "edit"}));
    let parked = (json!("parked"), json!("edit"), json!(at(40)));
    assert_eq!(run_of(&written(&store).1), parked, "parked, with its step");
    put(&store, 60, &json!({"state": "parked", "step": "rest"}));
    assert_eq!(run_of(&written(&store).1), parked, "a step of one parked");
    put(&store, 80, &json!({"state": "listening", "step": "rest"}));
    let woken = (json!("listening"), json!("rest"), json!(at(80)));
    assert_eq!(run_of(&written(&store).1), woken, "woken, with its step");
    put(&store, 100, &json!({"state": "busy", "step": "rest"}));
    assert_eq!(run_of(&written(&store).1), woken, "a run begun after isn't");
    let runs = (json!("busy"), json!("rest"), json!(at(100)));
    assert_eq!(run_of(&read(&store)), runs, "and is read as said");
}

// A run's words are held only under a stamp that is later than the
// file's and under five minutes on from it: one the same as the
// file's, one gone back and one five minutes on are written with
// their words, as each was before any was held.
#[test]
fn a_far_run_under_a_stamp_that_vouches_for_none_is_written() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    assert_eq!(written(&store), first, "a run under a later stamp isn't");
    put(&store, 0, &json!({"state": "parked"}));
    let same = (json!("parked"), Value::Null, json!(at(0)));
    assert_eq!(run_of(&written(&store).1), same, "under the file's own");
    assert_eq!(run_of(&read(&store)), same, "and is what is read");
    put(&store, 300, &json!({"state": "running"}));
    let fifth = (json!("running"), Value::Null, json!(at(300)));
    assert_eq!(run_of(&written(&store).1), fifth, "five minutes on");
    put(&store, 100, &json!({"step": "edit"}));
    let back = (json!("idle"), json!("edit"), json!(at(100)));
    assert_eq!(run_of(&written(&store).1), back, "under one gone back");
}

// The file may lack a run for five minutes of the node's own clock
// and no longer, however little the stamps moved: the first word
// its machine says past that is written whole, and what it lacks
// is counted anew from there.
#[test]
fn a_far_file_that_lacked_a_run_five_minutes_is_written_at_the_next_word() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    clock_on(4 * 60);
    put(&store, 40, &json!({"state": "running", "step": "a"}));
    assert_eq!(written(&store), first, "four minutes on, still unwritten");
    clock_on(6 * 60);
    put(&store, 60, &json!({"state": "running", "step": "b"}));
    let (which, lies) = written(&store);
    let sixth = (json!("running"), json!("b"), json!(at(60)));
    assert_eq!(run_of(&lies), sixth, "six minutes on, the word is written");
    clock_on(10 * 60);
    put(&store, 80, &json!({"state": "running", "step": "c"}));
    assert_eq!(
        written(&store),
        (which, lies),
        "and four minutes on from that write, the next is held"
    );
    let held = (json!("running"), json!("c"), json!(at(80)));
    assert_eq!(run_of(&read(&store)), held, "and read as said");
}

// A session that says a run and then nothing more is written by
// its link's keep, which comes each minute: touched while the file
// has lacked the run under five minutes and written whole once it
// has. A run said after that is held anew, counted from its own
// word.
#[test]
fn the_keep_of_a_far_session_writes_the_run_its_file_lacked_five_minutes() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running", "step": "edit"}));
    clock_on(4 * 60);
    age(&file(&store));
    keep(&store);
    assert_eq!(written(&store), first, "four minutes on, it is unwritten");
    assert_ne!(time(&file(&store)), Some(aged()), "and touched");
    clock_on(6 * 60);
    keep(&store);
    let (which, lies) = written(&store);
    let said = (json!("running"), json!("edit"), json!(at(20)));
    assert_eq!(run_of(&lies), said, "six minutes on, the keep writes it");
    assert_eq!(lies[MACHINE], json!("kestrel"), "as kestrel's word");
    assert_eq!(run_of(&read(&store)), said, "and it is read the same");
    clock_on(8 * 60);
    put(&store, 40, &json!({"state": "running", "step": "next"}));
    clock_on(12 * 60);
    age(&file(&store));
    keep(&store);
    assert_eq!(
        written(&store),
        (which, lies),
        "a step said since is held, and four minutes on it still is"
    );
    assert_ne!(time(&file(&store)), Some(aged()), "and its file touched");
}

// What the file lacks is counted from the first word it lacked, so
// a session that says a word each few seconds is written all the
// same: counted from the latest, such a file would never be.
#[test]
fn a_far_file_counts_what_it_lacks_from_the_first_word_it_lacked() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    clock_on(3 * 60);
    put(&store, 40, &json!({"state": "running", "step": "a"}));
    assert_eq!(written(&store), first, "three minutes on, still unwritten");
    clock_on(6 * 60);
    keep(&store);
    let later = (json!("running"), json!("a"), json!(at(40)));
    assert_eq!(
        run_of(&written(&store).1),
        later,
        "six minutes on from the first, the latest word is written"
    );
}

// A turn that came and went leaves the session as its file says
// it, but for its stamp, which the file's time vouches for: the
// file is owed no write for a run it never held.
#[test]
fn a_far_file_its_session_came_level_with_again_is_owed_no_write() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    put(&store, 40, &json!({}));
    clock_on(6 * 60);
    age(&file(&store));
    keep(&store);
    assert_eq!(written(&store), first, "the keep writes nothing");
    assert_ne!(time(&file(&store)), Some(aged()), "and touches it");
    let level = (json!("idle"), Value::Null, json!(at(40)));
    assert_eq!(run_of(&read(&store)), level, "read as last said");
}

// The file is another hand's to write too: a link that runs apart
// from the node writes each word whole. One that brought the file
// past the word held is not written over with it.
#[test]
fn the_keep_writes_no_run_over_a_file_brought_past_it() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    assert_eq!(written(&store), first, "the run is held unwritten");
    let mut past = says(30, &json!({"state": "parked"}));
    past[MACHINE] = json!("kestrel");
    write_over(&store.presence(), "there", &past);
    clock_on(6 * 60);
    keep(&store);
    let lies = (json!("parked"), Value::Null, json!(at(30)));
    assert_eq!(run_of(&written(&store).1), lies, "the later word stands");
    assert_eq!(run_of(&read(&store)), lies, "and is what is read");
}

// A mark of out of reach is made over what its machine last said,
// so the run held is written with it. One a link apart from the
// node laid in the file is the file's still under the run read
// over it.
#[test]
fn a_mark_of_out_of_reach_is_kept_with_the_run_held_of_its_session() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    assert_eq!(written(&store), first, "the run is held unwritten");
    let mut marked = first.1.clone();
    marked[UNREACHABLE] = json!(5);
    write_over(&store.presence(), "there", &marked);
    let read_marked = read(&store);
    let running = (json!("running"), Value::Null, json!(at(20)));
    assert_eq!(run_of(&read_marked), running, "the run is read over it");
    assert_eq!(read_marked[UNREACHABLE], json!(5), "under its mark");
    put(&store, 40, &json!({"state": "running"}));
    let back = written(&store).1;
    assert_eq!(back[UNREACHABLE], Value::Null, "carried again, unmarked");
    put(&store, 60, &json!({"state": "idle", "step": "edit"}));
    store
        .mark_unreachable("there", "kestrel", 7, Some(8), i64::MAX)
        .expect("marked out of reach");
    let lies = written(&store).1;
    let held = (json!("idle"), json!("edit"), json!(at(60)));
    assert_eq!(run_of(&lies), held, "a mark writes the run held");
    assert_eq!(lies[UNREACHABLE], json!(7), "with the mark");
}

// A word past what a presence may be is refused as it was, never
// held: what was held of the session stands.
#[test]
fn a_far_run_too_large_to_write_is_refused_and_never_held() {
    let (_dir, store) = begun();
    let first = written(&store);
    put(&store, 20, &json!({"state": "running"}));
    assert_eq!(written(&store), first, "the run is held unwritten");
    let large = says(40, &json!({"step": "x".repeat(PRESENCE_MOST)}));
    let refused = store.put_presence("there", "kestrel", &large);
    assert!(refused.is_err(), "a step too large is refused");
    let stands = (json!("running"), Value::Null, json!(at(20)));
    assert_eq!(run_of(&read(&store)), stands, "what was held stands");
    assert_eq!(written(&store), first, "and the file as it was");
}

// The count. A session at work for an hour says a word each twenty
// seconds: a new step and usage each time, and a turn begun or
// ended each minute. Its link keeps it each minute. Each word was
// a file staged and renamed in, 180 in the hour; held, the file is
// written each five minutes, 12 in the hour, and every word is
// read as said meanwhile.
#[test]
fn a_far_session_at_work_an_hour_is_written_twelve_times_where_it_was_180() {
    let (_dir, store) = begun();
    let mut which = written(&store).0;
    let mut whole = 0_u32;
    let mut count = |store: &Folders| {
        let now = written(store).0;
        if now != which {
            whole = whole.saturating_add(1);
        }
        which = now;
    };
    for word in 1..=180_u32 {
        let seconds = word.saturating_mul(20);
        let turn = (word / 3).is_multiple_of(2);
        let state = if turn { "running" } else { "idle" };
        let step = format!("step {word}");
        clock_on(u64::from(seconds));
        let words = json!({"state": state, "step": step, "usage": {"turns": word}});
        put(&store, i64::from(seconds), &words);
        count(&store);
        let said = (json!(state), json!(step), json!(at(i64::from(seconds))));
        assert_eq!(run_of(&read(&store)), said, "word {word} is read as said");
        if word.is_multiple_of(3) {
            keep(&store);
            count(&store);
        }
    }
    assert_eq!(
        whole, 12,
        "the files written whole in the hour: one each five minutes, 12, where each of \
         the 180 words wrote one"
    );
}
