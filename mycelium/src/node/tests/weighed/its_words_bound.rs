//! A carry that rides its machine's own word is held to as many
//! hyphae a machine as a machine takes on one machine's word.
//!
//! The machine a session lands on takes so many hyphae on the word
//! of one machine beside it and refuses the next, and it is asked
//! only once the session has written its handover and ended. Skiff
//! here keeps a line of each carry it ordered, as every node does:
//! the cases lay such lines in its record, each of a hypha of its
//! own that kestrel never said the machine it went to was given, and
//! hold skiff's node to refusing one hypha more by that record alone,
//! with its session still running, the machine beside asked nothing
//! and no line kept, and to holding back nothing its record doesn't
//! say rode its word to that machine.

use super::on_its_word::{OF_THE_REALM, quest_reads};
use super::*;
use crate::share::exchange::HELD_ON_ONE_WORD;

/// The id of the `nth` hypha skiff's record says it carried.
fn hypha(nth: usize) -> String {
    format!("QEST-20261107-H{nth:05}")
}

/// Lays in skiff's record of carries, all it keeps in `dir`, a line
/// of a carry it ordered `to` a machine of a session of each of
/// `hyphae`, the session and its time the line's own.
pub(in crate::node::tests) fn carried_each(dir: &Path, to: &str, hyphae: &[String]) {
    use std::io::Write as _;
    let mut record = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("carries.jsonl"))
        .expect("skiff's record of carries");
    for (nth, hypha) in hyphae.iter().enumerate() {
        let line = json!({
            "at": format!("2026-11-07T21:{:02}:{:02}Z", nth / 60, nth % 60),
            "by": "node@skiff", "session": format!("gone-{to}-{nth}"),
            "quest": hypha, "from": "skiff", "to": to, "why": "skiff is short of memory",
        });
        writeln!(record, "{line}").expect("a line of it");
    }
}

/// The first `many` hyphae of the cases.
pub(in crate::node::tests) fn hyphae(many: usize) -> Vec<String> {
    (0..many).map(hypha).collect()
}

/// Has kestrel have said, in what skiff keeps in `dir`, that
/// `machine` was given `hypha`.
fn said_given(dir: &Path, machine: &str, hypha: &str) {
    let state = dir.join("places").join("state");
    let mark = state.join("siblings").join(machine).join(hypha);
    fs::create_dir_all(&mark).expect("the mark's folder");
    fs::write(mark.join("given"), "").expect("kestrel said it was given the hypha");
}

/// What lays skiff's record, and what kestrel said, in a folder.
type Lays<'lay> = &'lay dyn Fn(&Path);

/// What skiff's node says of a carry to heron of its session's
/// hypha once its record says it sent heron as many as one takes.
fn refused_at_the_bound() -> String {
    format!(
        "skiff has sent heron {HELD_ON_ONE_WORD} hyphae on its own word, its most to one \
         machine, and 7WRKR1's is none of them, so it isn't carried: ask for another machine"
    )
}

#[tokio::test]
async fn a_hypha_past_the_bound_is_refused_with_its_session_untold_and_no_line_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(dir.path(), OF_THE_REALM);
    carried_each(dir.path(), "heron", &hyphae(HELD_ON_ONE_WORD));
    let record = dir.path().join("carries.jsonl");
    let before = fs::read_to_string(&record).expect("skiff's record of carries");
    let mut asks = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
    let refused = refused_at_the_bound();
    // Asked twice: a carry refused for the count is no carry kept,
    // so it opens heron to its hypha no more the second time. Skiff
    // is stopped before either answer is judged, so a carry it made
    // where it should have refused goes no further.
    let first = session_asks(&machine, carry_to("heron")).await;
    let again = session_asks(&machine, carry_to("heron")).await;
    stopped(&machine);
    for (asking, said) in [("first", first), ("again", again)] {
        assert_eq!(
            said["Err"].as_str(),
            Some(refused.as_str()),
            "asked {asking}, one hypha more than heron takes on skiff's word is refused by \
             skiff's own count: {said}"
        );
    }
    assert!(
        refused.chars().count() < 240,
        "in under 240 characters: {}",
        refused.chars().count()
    );
    assert!(
        asks.try_recv().is_err(),
        "heron is asked nothing of a carry skiff refuses itself"
    );
    assert!(
        told_its_session(dir.path()).is_empty(),
        "its session is told nothing, so it writes no handover and ends nowhere"
    );
    assert_eq!(
        fs::read_to_string(&record).expect("skiff's record of carries"),
        before,
        "and no line of the carry refused is kept"
    );
}

#[tokio::test]
async fn a_hypha_counts_toward_the_bound_only_where_its_record_says_it_rode_its_word_there() {
    let one_fewer = |dir: &Path| carried_each(dir, "heron", &hyphae(HELD_ON_ONE_WORD - 1));
    let its_own_among = |dir: &Path| {
        let mut held = hyphae(HELD_ON_ONE_WORD - 1);
        held.push(QUEST.to_owned());
        carried_each(dir, "heron", &held);
    };
    let to_another = |dir: &Path| carried_each(dir, "tern", &hyphae(HELD_ON_ONE_WORD));
    let one_given = |dir: &Path| {
        carried_each(dir, "heron", &hyphae(HELD_ON_ONE_WORD));
        said_given(dir, "heron", &hypha(7));
    };
    // One more than heron takes, with one of them given to heron
    // by kestrel and as many again sent to tern: heron's count is
    // as many as it takes, said so, and none of the others'.
    let as_many_counted = |dir: &Path| {
        carried_each(dir, "heron", &hyphae(HELD_ON_ONE_WORD + 1));
        said_given(dir, "heron", &hypha(7));
        carried_each(dir, "tern", &hyphae(HELD_ON_ONE_WORD));
    };
    let lays: [(&str, Lays<'_>, bool); 5] = [
        ("one hypha fewer than heron takes", &one_fewer, true),
        ("its own hypha among those sent", &its_own_among, true),
        ("as many as one takes, sent to tern", &to_another, true),
        ("one of them given to heron by kestrel", &one_given, true),
        (
            "one more, one given and others to tern",
            &as_many_counted,
            false,
        ),
    ];
    for (which, lay, goes) in lays {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_given_a_session_alone(dir.path(), &store).await;
        quest_reads(dir.path(), OF_THE_REALM);
        lay(dir.path());
        let mut asks = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
        let said = session_asks(&machine, carry_to("heron")).await;
        stopped(&machine);
        if !goes {
            assert_eq!(
                said["Err"].as_str(),
                Some(refused_at_the_bound().as_str()),
                "with {which}, skiff counts as many as heron takes and refuses: {said}"
            );
            assert!(
                asks.try_recv().is_err(),
                "with {which}, heron is asked nothing"
            );
            continue;
        }
        assert_eq!(
            said,
            json!({"Ok": {"Carrying": {"quest": QUEST, "to": "heron"}}}),
            "with {which}, its node carries it on"
        );
        assert!(
            handed(&mut asks).await.is_some(),
            "with {which}, heron is asked first"
        );
    }
}
