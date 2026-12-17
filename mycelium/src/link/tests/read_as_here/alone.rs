//! A quest asked for a session that runs in no hold on its machine,
//! as a conversation a pi host runs does: its node proves which one
//! session asks and says that session alone. The realm bounds its
//! read as it does a held session's, so this machine's book is asked
//! of the session, on a line that bears no hold, and judges it by
//! the starts that brought that session in or back. What stays out
//! is what stays out of a held session's read: one a strict start
//! brought, and an ask that names neither a hold nor a session.

use super::beside::{ALONE, linked_as};
use super::*;

/// Where a session tern's node proved asks runs: in no hold, so its
/// node says the session and nothing else.
fn in_no_hold() -> Value {
    json!({"session": SESSION})
}

/// The ask skiff's node hears of whether [`SESSION`] on tern, said
/// with no hold, reads as here.
fn of_its_session() -> Value {
    json!({"ReadsAsHere": {"machine": "tern", "session": SESSION}})
}

// Joel's word, that anything on one realm should have access to the
// same information: a session inside a pi host is of the realm as a
// held one is, and its node proves it by its spawner where no hold
// can name it.
#[tokio::test]
async fn a_session_said_with_no_hold_is_read_a_quest_its_machine_was_never_given() {
    let mut home = Home::linked(YES, Some("# Ours\n")).await;
    let (answer, heard) = home.answers(1, &in_no_hold()).await;
    assert_eq!(
        answer,
        Ok(record_alone(OURS)),
        "a quest tern was never given is answered to a session tern's node proved, though \
         it runs in no hold"
    );
    let asked_by = json!({"machine": "tern", "by": BY});
    assert_eq!(
        heard,
        [
            of_its_session(),
            json!({"Hypha": {"quest": OURS, "asked_by": asked_by}})
        ],
        "skiff's node is asked of the session alone, on a line that bears no hold, once, \
         and then for the quest"
    );
}

#[tokio::test]
async fn a_session_said_with_no_hold_that_a_strict_start_brought_is_read_no_quest() {
    let mut home = Home::linked(STRICT, Some("# Ours\n")).await;
    assert_eq!(
        home.answers(1, &in_no_hold()).await,
        (
            Err(not_as_here("that hold was started strict")),
            vec![of_its_session()]
        ),
        "refused as a held session a strict start began is, its node asked for no quest"
    );
}

// A node from before this read reads the ask too, and judges it by
// its marks as it does one that names nothing: the ask gained no
// word, so no end refuses its frame.
#[test]
fn a_quests_ask_that_says_a_session_and_no_hold_is_a_frame_any_end_reads() {
    assert_eq!(
        serde_json::to_value(asked_for(7, OURS, &in_no_hold())).expect("a frame is written"),
        json!({"Hypha": {"ask": 7, "quest": OURS, "by": BY, "session": SESSION}}),
        "the session is written and no hold, in the words an ask already bore"
    );
}

// A laptop's node hangs from no machine and asks the workers its
// links reach, each of which proves the laptop by its link alone;
// and a worker asks the workers beside it. Each end reads the
// session as a worker of its own would be read.
#[tokio::test]
async fn a_machine_beside_and_one_proved_alone_are_read_a_quest_for_a_session_in_no_hold() {
    for worker in [true, false] {
        let shown = "---\nrealm: work\n---\n# Ours\n";
        let mut skiff = linked_as((A_MADE, worker), YES, shown).await;
        let (answer, heard) = skiff.answers(1, ALONE, &in_no_hold()).await;
        assert_eq!(
            answer,
            Ok(record_alone(ALONE)),
            "tern, a worker beside skiff ({worker}) or a machine its link proved alone, is \
             read a quest it was never given for a session its node proved"
        );
        assert_eq!(
            heard.first(),
            Some(&of_its_session()),
            "and skiff's book is asked of the session alone ({worker})"
        );
    }
}
