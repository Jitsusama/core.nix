//! What a hold's holder couldn't start, told once to whoever leads
//! the session of that hold, or to its hold's starter and owner by
//! the book where the node reads no session of it: in the one notice
//! of a session let go as its hold parks, and in a notice of its own
//! of a hold that fell back and runs or that stays parked.

use std::fs;
use std::time::{Duration, SystemTime};

use super::kept::{parks, rests};
use super::unsaid::{booked, hangs_up, later, told, told_saying};
use super::{says, stands};
use crate::hold::outcome::unstarted::{self, AsHeld, Failed, Named, Unstarted};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// When the starts kept here failed, long before any look.
const AT: &str = "2026-12-18T05:44:10Z";

/// What a holder keeps of a bare `pi` named for hold 5e551011 that
/// the system couldn't find at [`AT`], with no word yet of the
/// command held before.
fn tried() -> Unstarted {
    Unstarted {
        id: "5e551011".to_owned(),
        at: AT.to_owned(),
        named: Some(Named::Again),
        program: "pi".to_owned(),
        words: 3,
        error: "No such file or directory (os error 2)".to_owned(),
        errno: Some(2),
        failed: Failed::Program,
        build: None,
        as_held: None,
    }
}

/// Has the holder of hold 5e551011 keep `tried` beside its record.
fn keeps(shared: &Shared<Memory>, tried: &Unstarted) {
    unstarted::keep(&shared.held, tried).expect("what it tried is kept");
}

/// What the node of `shared` told of a start that failed: the group
/// each finding went to, and its words.
fn heard(shared: &Shared<Memory>) -> Vec<(String, String)> {
    told_saying(shared, &["its holder couldn't start"])
}

/// What the node's mark beside hold 5e551011 says it told, if it
/// stands.
fn marked(shared: &Shared<Memory>) -> Option<String> {
    fs::read_to_string(unstarted::told(&shared.held, "5e551011")).ok()
}

/// Has the node's mark beside hold 5e551011 read as written
/// `minutes` ago.
fn marked_ago(shared: &Shared<Memory>, minutes: u64) {
    let then = SystemTime::now() - Duration::from_secs(minutes * 60);
    fs::File::options()
        .write(true)
        .open(unstarted::told(&shared.held, "5e551011"))
        .and_then(|mark| mark.set_modified(then))
        .expect("the mark is made older");
}

// A node named a command for a hold that its holder couldn't start,
// and the holder fell back to the command it held before: the
// session came up, and no cell learned that its naming was wrong,
// so the next naming would be the same. Whoever leads the session
// is told what the holder tried, once, with where the rest is read;
// the node marks beside the hold that it told, so neither a later
// look nor a node started after it tells it again.
#[tokio::test(start_paused = true)]
async fn a_hold_that_fell_back_is_told_once_to_whoever_leads_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    keeps(
        &shared,
        &Unstarted {
            as_held: Some(AsHeld::Started),
            ..tried()
        },
    );

    holdings.let_go_ended(&shared);

    let said = heard(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "its lead is told, and its hold's starter and owner"
    );
    let text = &said[0].1;
    for part in [
        "3WRKR5 on skiff, held 5e551011, titled \"Mend the 'gate'\": at 2026-12-18T05:44:10Z \
         its holder couldn't start pi as it was named: No such file or directory (os error \
         2); the holder started its program as it was held before; its session is 05f6.\n\
         This node woke no program, started none and ended none by it, and says this once.",
        "`mycelium holds 5e551011` on skiff says what it tried.",
    ] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
    assert!(
        !text.contains("hung up") && !text.contains("as ended"),
        "and nothing of an end, since the session runs: {text}"
    );
    assert_eq!(
        says("told OAR001 that 05f6, held as 5e551011, couldn't be started as it was named"),
        1,
        "and the log says whom it told"
    );
    assert_eq!(marked(&shared).as_deref(), Some(AT), "the node marks it");
    assert!(stands(&shared.store, "05f6"), "and nothing is let go by it");

    holdings.let_go_ended(&shared);
    later(6).await;
    holdings.let_go_ended(&shared);
    Holdings::default().let_go_ended(&shared);
    assert_eq!(
        heard(&shared).len(),
        3,
        "no later look tells it again, nor a node started after"
    );
}

// A program may name the same command again each time it runs as
// it was held, and its holder can't keep it from that: each start
// that fails is kept anew. Told at each, the node would speak to a
// hold's cells as often as a program below that hold chose. So of
// one hold it tells no more than one in five minutes, by its own
// mark's age, and then tells the last.
#[tokio::test(start_paused = true)]
async fn a_start_that_fails_again_is_told_once_five_minutes_are_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    let fell_back = Unstarted {
        as_held: Some(AsHeld::Started),
        ..tried()
    };
    keeps(&shared, &fell_back);
    holdings.let_go_ended(&shared);
    assert_eq!(heard(&shared).len(), 2, "the first is told: by the book");

    let again = Unstarted {
        at: "2026-12-18T05:45:30Z".to_owned(),
        ..fell_back
    };
    keeps(&shared, &again);
    holdings.let_go_ended(&shared);
    assert_eq!(heard(&shared).len(), 2, "the next is not told so soon");
    assert_eq!(marked(&shared).as_deref(), Some(AT), "nor marked as told");

    marked_ago(&shared, 6);
    holdings.let_go_ended(&shared);
    let said = heard(&shared);
    assert_eq!(said.len(), 4, "it is told once five minutes are over");
    assert!(
        said.iter()
            .any(|(_, text)| text.contains("at 2026-12-18T05:45:30Z its holder")),
        "as the last that failed: {said:?}"
    );
}

// Two questions reached one parked hold more than an hour apart.
// The first mark stays, but names only that try. Each asker hears
// once, about the start its own question woke the hold for.
#[tokio::test(start_paused = true)]
async fn a_second_asker_is_told_when_the_same_parked_hold_fails_to_start_again() {
    use super::rouse::{hold_of, lands, line, parked_worker_machine, woken_for};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut expected = Vec::new();
    for (n, asker) in [(1, "FIRST1"), (2, "OTHER2")] {
        if n == 2 {
            later(74).await;
            marked_ago(&shared, 74);
        }
        let mut question = line(n, "@3WRKR5", "question");
        question["from"] = serde_json::json!(asker);
        question["id"] =
            serde_json::json!(format!("{}-{asker}-4242-ab12cd", super::super::NOW + n));
        let id = lands(&shared, &question).await;
        assert_eq!(woken_for(&wake), Some(id), "each question wakes the hold");
        fs::remove_file(&wake).expect("the wake is spent");
        let failed = Unstarted {
            at: jiff::Timestamp::now().to_string(),
            ..tried()
        };
        keeps(&shared, &failed);
        holdings.let_go_ended(&shared);
        holdings.let_go_ended(&shared);
        assert_eq!(marked(&shared), Some(failed.at));
        expected.push(format!("peer.{}", asker.to_ascii_lowercase()));
        let to: Vec<_> = heard(&shared).into_iter().map(|(to, _)| to).collect();
        assert_eq!(to, expected, "wanted: each asker told once at its own try");
    }
}

// A question that lands while the wake this node wrote for an earlier
// one stands is settled against that wake, and none is written again.
// Its asker waits on the same start, so the notice that the holder
// couldn't start goes to it too. A line that is no question adds
// nobody, and a wake this node didn't write names no asker.
#[tokio::test(start_paused = true)]
async fn a_question_settled_against_a_standing_wake_has_its_asker_told_too() {
    use super::rouse::{hold_of, lands, line, parked_worker_machine, woken_for};

    for (ours, intent, tells) in [
        (true, "question", true),
        (true, "hold", false),
        (false, "question", false),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, holdings) = parked_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        booked(&shared);
        let mut wanted = vec!["peer.oar001", "peer.own001"];
        if ours {
            let first = lands(&shared, &line(1, "@3WRKR5", "question")).await;
            assert_eq!(woken_for(&wake), Some(first));
            wanted.push("peer.7wrkr1");
        } else {
            fs::write(&wake, "{}").expect("a wake this node didn't write");
        }
        let stood = fs::read(&wake).expect("the wake stands");
        let mut next = line(2, "@3WRKR5", intent);
        next["from"] = serde_json::json!("OTHER2");
        next["id"] = serde_json::json!(format!("{}-OTHER2-4242-ab12cd", super::super::NOW + 2));
        lands(&shared, &next).await;
        assert_eq!(fs::read(&wake).ok(), Some(stood), "no second wake");
        fs::remove_file(&wake).expect("the wake is spent");
        let failed = Unstarted {
            at: jiff::Timestamp::now().to_string(),
            ..tried()
        };
        keeps(&shared, &failed);
        holdings.let_go_ended(&shared);
        holdings.let_go_ended(&shared);
        let said = heard(&shared);
        let to: Vec<_> = said.iter().map(|(to, _)| to.as_str()).collect();
        if tells {
            wanted.push("peer.other2");
        }
        wanted.sort_unstable();
        assert_eq!(
            to, wanted,
            "wanted: the second asker beside the first: {said:?}"
        );
    }
}

// A session let go as its hold parked was told as one whose holder
// parked it for a cause the node couldn't tell from another, though
// the holder had kept the cause beside the hold: a start that
// failed. Its one notice says that, where it is read, and what tries
// the start again; and since that notice told it, no other does.
#[tokio::test(start_paused = true)]
async fn a_session_let_go_as_its_hold_parks_is_told_what_its_holder_couldnt_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    keeps(&shared, &tried());
    rests(&hold, true);

    holdings.let_go_ended(&shared);

    let said = told(&shared);
    assert_eq!(said.len(), 3, "its lead and the book's are told: {said:?}");
    let text = &said[0].1;
    let why = "and its hold has parked with no word from it of a park, so this node holds it \
               as ended; at 2026-12-18T05:44:10Z its holder couldn't start pi as it was \
               named: No such file or directory (os error 2); `mycelium holds 5e551011` \
               there says what it tried, and a key in its window tries that start again; its \
               session is 05f6.";
    assert!(text.contains(why), "it says why it parked: {text}");
    assert!(
        !text.contains("can't tell from another park"),
        "and not that the node can't tell: {text}"
    );
    assert!(!stands(&shared.store, "05f6"), "and it is let go");
    assert_eq!(marked(&shared).as_deref(), Some(AT), "the node marks it");

    later(2).await;
    holdings.let_go_ended(&shared);
    assert_eq!(heard(&shared).len(), 3, "no notice of its own follows");
}

// Where the command held before couldn't start either, the notice
// says so; and of a start no naming gave, that it couldn't start
// again.
#[tokio::test(start_paused = true)]
async fn the_notice_says_whether_the_command_held_failed_too_and_whether_one_was_named() {
    for (tried, clause) in [
        (
            Unstarted {
                as_held: Some(AsHeld::Unstarted),
                ..tried()
            },
            "its holder couldn't start pi as it was named: No such file or directory (os \
             error 2); nor could it start the command held before; `mycelium holds",
        ),
        (
            Unstarted {
                named: None,
                ..tried()
            },
            "its holder couldn't start pi again: No such file or directory (os error 2); \
             `mycelium holds",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        let holdings = Holdings::default();
        let hold = shared.held.join("5e551011.json");
        hangs_up(&shared, &holdings, Some("LEAD01"));
        keeps(&shared, &tried);
        rests(&hold, true);

        holdings.let_go_ended(&shared);

        let said = told(&shared);
        assert_eq!(said.len(), 1, "its lead is told: {said:?}");
        assert!(said[0].1.contains(clause), "it says {clause:?}: {said:?}");
    }
    assert_eq!(
        says("told LEAD01 that 05f6, which hung up in the hold 5e551011"),
        2,
        "each as one let go"
    );
}

// A session that said its own park is kept for its hold, and nothing
// is told of it: so where the start its hold then makes for it fails,
// it stays parked with nobody the wiser, as a session a node couldn't
// resume does. Its hold's starter and owner are told, once, and the
// presence is kept as it was.
#[tokio::test(start_paused = true)]
async fn a_session_kept_parked_whose_start_fails_is_told_and_stays_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    parks(&shared, &holdings, &hold);
    holdings.let_go_ended(&shared);
    assert!(heard(&shared).is_empty(), "a park alone tells nothing");
    keeps(
        &shared,
        &Unstarted {
            named: Some(Named::Resume),
            ..tried()
        },
    );

    holdings.let_go_ended(&shared);
    holdings.let_go_ended(&shared);

    let said = heard(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "by the book, once");
    let text = &said[0].1;
    let what = "3WRKR5 on skiff, held 5e551011, titled \"untitled\": its hold is parked, and \
                at 2026-12-18T05:44:10Z its holder couldn't start pi as it was named: No such \
                file or directory (os error 2); the hold stays parked, and a key or a \
                message tries that start again; its session is 05f6.";
    assert!(text.contains(what), "it says {what:?}: {text}");
    assert!(stands(&shared.store, "05f6"), "and its presence is kept");
}

// A hold may run no session this node reads: a program that never
// presented, or a session let go before its start failed. The book
// still names who started the hold and whom it is for, so they are
// told of the hold alone, once a session has had its 45 seconds to
// present there.
#[tokio::test(start_paused = true)]
async fn a_hold_this_node_reads_no_session_of_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let soon = jiff::Timestamp::now().to_string();
    keeps(
        &shared,
        &Unstarted {
            at: soon,
            as_held: Some(AsHeld::Started),
            ..tried()
        },
    );
    holdings.let_go_ended(&shared);
    assert!(heard(&shared).is_empty(), "a session may present there yet");

    keeps(
        &shared,
        &Unstarted {
            as_held: Some(AsHeld::Started),
            ..tried()
        },
    );
    holdings.let_go_ended(&shared);
    holdings.let_go_ended(&shared);

    let said = heard(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "by the book, once");
    assert_eq!(
        said[0].1,
        "The hold 5e551011 on skiff: at 2026-12-18T05:44:10Z its holder couldn't start pi as \
         it was named: No such file or directory (os error 2); the holder started its \
         program as it was held before; this node reads no session of that hold.\nThis node \
         woke no program, started none and ended none by it, and says this once. This is \
         told to the starter and owner the book of starts names for that hold. `mycelium \
         holds 5e551011` on skiff says what it tried."
    );
}

// Where the book names nobody and no session presents, nobody can
// be told: whoever keeps the machine reads it in the node's log,
// once, and the mark stands so no look says it again.
#[tokio::test(start_paused = true)]
async fn with_nobody_to_tell_the_log_says_so_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    keeps(&shared, &tried());

    holdings.let_go_ended(&shared);
    holdings.let_go_ended(&shared);

    assert!(heard(&shared).is_empty(), "nobody is told");
    assert_eq!(
        says(
            "nobody is told that the hold 5e551011 couldn't be started as it was named: \
             this node reads no session of it and the book names no starter or owner of it"
        ),
        1,
        "and the log says so, once"
    );
    assert_eq!(marked(&shared).as_deref(), Some(AT), "the node marks it");
}
