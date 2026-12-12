//! What the row of a session more kept lines than one name says,
//! in the edges its first cases left.
//!
//! On 12 December 2026 a session two lines keep began to say that a
//! hand begins it, with the cause `kept-twice` and the strictest
//! fence any of its lines says (`returning.rs`). These pin what that
//! left held by nothing: the cause said first where a node begins
//! none, the fence of a pair where one line took the other over,
//! the word as a row writes it, a row judged again where only who
//! keeps its session moved, and which of its lines its row is made
//! of.

use super::begins_again::booted;
use super::returning::{ended_here, kept_before, kept_ran, row};
use super::*;

/// Has the line `dir` keeps of the hold `id` say each word of
/// `more` too.
fn says_too(dir: &Path, id: &str, more: &Value) {
    let file = dir.join("comes-back").join(format!("{id}.json"));
    let mut line: Value =
        serde_json::from_slice(&fs::read(&file).expect("its line")).expect("a line in JSON");
    for (word, said) in more.as_object().expect("words to say") {
        line[word] = said.clone();
    }
    fs::write(file, line.to_string()).expect("its line");
}

// A node started to begin none says so of every session, one two
// lines keep among them: that cause is said first, since it holds
// of the session however its lines stand.
#[tokio::test]
async fn a_session_kept_twice_on_a_node_that_begins_none_says_that_cause_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_before(dir.path(), "g1", "s-twin");
    kept_before(dir.path(), "g2", "s-twin");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    ended_here(&skiff, "s-twin", "LANE01");
    let says = row(&skiff, "s-twin")["returning"].clone();
    assert_eq!(says["begins"], "hand", "a hand begins it: {says}");
    assert_eq!(
        says["cause"], "begins-none",
        "by how its node was started, said first: {says}"
    );
}

// Where one of two lines took the other over, the node begins the
// session by the newer line and in that line's own fence. The row
// reads every line an earlier boot left, so it says the strictest
// fence either says: stricter than the node begins it in where the
// older line was the stricter. No reader begins a session its node
// begins, so nothing acts on the difference; this holds it as it
// is until one rule tells both.
#[tokio::test]
async fn a_pair_where_one_line_took_the_other_over_says_the_stricter_fence_of_the_two() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_ran(dir.path(), "o1", "s-one", &json!("strict"));
    kept_ran(dir.path(), "n1", "s-one", &json!("none"));
    let took = json!({"took": "o1", "since": "2026-12-09T06:00:00Z"});
    says_too(dir.path(), "n1", &took);
    let skiff = booted(dir.path());
    ended_here(&skiff, "s-one", "LANE01");
    let says = row(&skiff, "s-one")["returning"].clone();
    assert_eq!(
        says["ran"], "strict",
        "the row says the older line's stricter fence: {says}"
    );
    assert_eq!(
        says["begins"], "node",
        "though the pair is one line's, the newer, and its node begins it: {says}"
    );
    assert_eq!(says["cause"], Value::Null, "so no cause is said: {says}");
}

// The word a row writes for that cause is the one a reader is told
// of, and it is read back as the cause it was.
#[test]
fn the_cause_of_a_session_kept_twice_is_written_as_the_word_a_reader_is_told() {
    let said = json!({"state": "waits", "was": "w1", "begins": "hand", "cause": "kept-twice"});
    let read: record::Returning = serde_json::from_value(said.clone()).expect("a return is read");
    assert_eq!(
        read.cause,
        Some(record::Cause::KeptTwice),
        "the word is read as the cause"
    );
    assert_eq!(
        serde_json::to_value(read).expect("a return in JSON"),
        said,
        "and written as it was read"
    );
}

// A line this boot asked of and was refused says that refusal as
// its why, whatever stands beside it. So where a second line that
// kept its session goes, nothing its row is made of moves but who
// begins it, and the row is judged again all the same. No road in
// the node leaves two such lines today, as no look asks of a
// session two lines keep: this holds the telling for a why that
// one day doesn't turn on the second line.
#[tokio::test]
async fn a_row_is_judged_again_where_only_who_keeps_its_session_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let boot = store::folders::boot_id().expect("this boot's id");
    let refused = json!({"again": {"boot": boot, "at": "2026-12-12T01:00:00Z",
                                   "why": "its start was refused", "waits": 1}});
    for id in ["g1", "g2"] {
        kept_before(dir.path(), id, "s-twin");
        says_too(dir.path(), id, &refused);
    }
    let skiff = booted(dir.path());
    ended_here(&skiff, "s-twin", "LANE01");
    let says = row(&skiff, "s-twin")["returning"].clone();
    assert_eq!(says["cause"], "kept-twice", "two lines keep it: {says}");
    // Its row is made of one of the two lines, and the other is
    // the one that goes.
    let other = if says["was"] == "g1" { "g2" } else { "g1" };
    let gone = dir.path().join("comes-back").join(format!("{other}.json"));
    fs::remove_file(gone).expect("the other line is taken away");
    let before = skiff
        .judgements
        .begun
        .load(std::sync::atomic::Ordering::SeqCst);
    let mut ended = skiff.judgements.ended.subscribe();
    skiff.returns_read(false);
    let judged = async { ended.wait_for(|pass| *pass > before).await.map(|_| ()) };
    assert!(
        matches!(tokio::time::timeout(PATIENCE, judged).await, Ok(Ok(()))),
        "the read asks a judgement of its own, as who keeps the session moved"
    );
    let told = row(&skiff, "s-twin")["returning"].clone();
    assert_eq!(told["was"], says["was"], "by the line that stayed: {told}");
    assert_eq!(told["why"], says["why"], "its why as it was: {told}");
    assert_eq!(told["begins"], "node", "its node begins it now: {told}");
    assert_eq!(told["cause"], Value::Null, "with no cause: {told}");
}

// The row of a session two lines keep was made of whichever line
// the folder's listing gave last, so the hold its `was` names
// turned on the folder and not on the lines. It is made of the
// line whose hold began last, read as a time and not as a word,
// and of the one whose id sorts last where both began at once, so
// it says the same wherever it is read. Each pair lies under the
// same two names, made in the same order, so a listing that chose
// between them by name or by age is right for one of a pair at
// most.
#[tokio::test]
async fn the_row_of_a_session_kept_twice_is_made_of_the_line_whose_hold_began_last() {
    const FIVE: &str = "2026-12-09T05:00:00Z";
    const HALF_A_SECOND_ON: &str = "2026-12-09T05:00:00.5Z";
    const SIX: &str = "2026-12-09T06:00:00Z";
    let pairs = [
        ((FIVE, SIX), "g2", "an hour later"),
        ((SIX, FIVE), "g1", "an hour later"),
        ((FIVE, HALF_A_SECOND_ON), "g2", "half a second later"),
        ((HALF_A_SECOND_ON, FIVE), "g1", "half a second later"),
        ((FIVE, FIVE), "g2", "at once, so by its id"),
    ];
    for ((first, second), newest, how) in pairs {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for (id, since) in [("g1", first), ("g2", second)] {
            kept_before(dir.path(), id, "s-twin");
            says_too(dir.path(), id, &json!({"since": since}));
        }
        let skiff = booted(dir.path());
        ended_here(&skiff, "s-twin", "LANE01");
        let says = row(&skiff, "s-twin")["returning"].clone();
        assert_eq!(
            says["was"], newest,
            "its row is made of the line whose hold began {how}: {says}"
        );
    }
}

// A line whose hold says no time that reads counts as begun first,
// so the row is the other line's, whichever of the two names it
// lies under: a line that can say when its hold began is the one
// believed over one that can't.
#[tokio::test]
async fn a_line_that_says_no_time_its_hold_began_makes_the_row_of_neither_pair() {
    const FIVE: &str = "2026-12-09T05:00:00Z";
    const NO_TIME: &str = "some while ago";
    for ((first, second), timed) in [((NO_TIME, FIVE), "g2"), ((FIVE, NO_TIME), "g1")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for (id, since) in [("g1", first), ("g2", second)] {
            kept_before(dir.path(), id, "s-twin");
            says_too(dir.path(), id, &json!({"since": since}));
        }
        let skiff = booted(dir.path());
        ended_here(&skiff, "s-twin", "LANE01");
        let says = row(&skiff, "s-twin")["returning"].clone();
        assert_eq!(
            says["was"], timed,
            "its row is made of the line that says when its hold began: {says}"
        );
    }
}

// Where both holds began at once the row is made of the line whose
// id sorts last, whichever of the two was kept first: the order
// the lines were laid in their folder chooses nothing.
#[tokio::test]
async fn where_both_holds_began_at_once_the_row_is_the_later_ids_whichever_was_kept_first() {
    for order in [["g1", "g2"], ["g2", "g1"]] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for id in order {
            kept_before(dir.path(), id, "s-twin");
        }
        let skiff = booted(dir.path());
        ended_here(&skiff, "s-twin", "LANE01");
        let says = row(&skiff, "s-twin")["returning"].clone();
        assert_eq!(
            says["was"], "g2",
            "its row is made of the line whose id sorts last, kept in the order {order:?}: {says}"
        );
    }
}
