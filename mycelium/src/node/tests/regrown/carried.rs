//! A regrow of a session another machine keeps, carried to that
//! machine's node over the link with it; and such an ask as the node
//! it is handed to answers one that no link's end hands it. Each ask
//! is said as the JSON a client writes, and the other machine is a
//! stand-in for the link reaching it.

use super::*;

/// Skiff's node after a boot, asked by the person, knowing tern's
/// session `s-far`, addressed `FAR001`, by a presence tern said.
fn knowing_terns(dir: &Path) -> Shared<Memory> {
    let skiff = asked_by(dir, By::Person);
    let afar = json!({"session": "s-far", "addresses": ["FAR001"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    (skiff.store.put_presence("s-far", "tern", &afar)).expect("tern's session is kept");
    skiff.read_sessions();
    skiff
}

// A node regrows only by a line it kept, so a cell that found a
// session of another machine gone was told to ask there, where it
// has no hands. The node asked carries the ask to the machine that
// keeps the session, and says what that machine's node answers.
#[tokio::test]
async fn a_regrow_of_another_machines_session_is_asked_of_that_machine_and_its_answer_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knowing_terns(dir.path());
    // Tern's stand-in answers a start and refuses all else in words
    // of its own, so those words say the ask reached it.
    let _started = skiff.asks.starting_as("tern", "7e7e7e7e");

    let answered = refused(&skiff, dir.path(), "FAR001").await;

    assert_eq!(
        answered.as_deref(),
        Ok("only a start is answered here"),
        "tern is asked, and what it answers is said as it said it"
    );
}

// An ask that went and wasn't answered may have ended a hold and
// begun another there, so it is asked once and its asker told that
// it went, that no answer came and how to see whether it regrew.
#[tokio::test]
async fn a_regrow_asked_of_another_machine_and_unanswered_says_it_went_and_how_to_see() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knowing_terns(dir.path());
    skiff.asks.dropping_unanswered_as("tern");

    let answered = refused(&skiff, dir.path(), "s-far").await;

    assert_eq!(
        answered.as_deref(),
        Ok(
            "tern was asked to regrow s-far and no answer came: the link to tern dropped \
             before it answered. It may have: `mycelium sessions` says whether it is present"
        ),
        "what went to tern and came back unanswered"
    );
}

/// What skiff's node answers the regrow of `s-here` that a client
/// says tern's node asks of it for the person, where it refuses.
async fn refused_for_tern(skiff: &Shared<Memory>) -> Option<String> {
    let asked = json!({"RegrowFor": {"from": "tern", "session": "s-here", "by": "Person"}});
    let answered = answers(skiff, asked).await;
    answered["Err"].as_str().map(str::to_owned)
}

// A session's process can say a link's words at this socket and name
// any machine as the one that asks, so a regrow for another machine
// is taken only from the proved end of the link with it, and refused
// in one fixed line that names nothing the asker chose.
#[tokio::test]
async fn a_regrow_for_another_machine_is_taken_from_no_asker_but_the_end_of_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_by(dir.path(), By::Person);
    let ran = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-here", "HERE01"), &ran);

    // Where sessions run as the node's account any of them opens
    // this socket, so nothing tells a link's end from another.
    skiff.starts_apart = false;
    assert_eq!(
        refused_for_tern(&skiff).await.as_deref(),
        Some(
            "skiff regrows no session at another machine's asking: its sessions run as its \
             node's own account, so nothing here tells a link's end from any other process. \
             Ask it there"
        ),
        "on a machine whose sessions run as its node's account"
    );
    // Where they run apart, an asker that holds no claim of the
    // node's on tern is no end of its link with tern.
    skiff.starts_apart = true;
    assert_eq!(
        refused_for_tern(&skiff).await.as_deref(),
        Some(
            "skiff regrows a session for another machine only as the end of its link with \
             that machine hands the ask on, and this asker isn't proved that end"
        ),
        "from an asker nothing proves the end of a link with tern"
    );
    assert!(
        !dir.path().join("given").exists() && line(dir.path(), "a1").is_some(),
        "and nothing is begun or taken away for either"
    );
}
