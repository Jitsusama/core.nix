//! A clearing for a session that lives on another machine than the
//! one its link reaches: the person clears an ask of a session a
//! stub told them of, with an answer that says `cleared` in place
//! of a choice. It grants nothing a choice or their words would,
//! so it goes the way a pick goes and no other steer does: across
//! the link with the machine on its frame, and from the end that
//! hears it to that end's node, written into no inbox there. What
//! an end says of one it hands to nobody says a clearing, never a
//! pick. On its session's own machine it is marked by the surface
//! said beside it, as any steer its maker checked is.

use super::passed::{
    ON_WREN, answered_on, asked_to_pass, handed_for_wren, passing_on, told_of_wren, written,
};
use super::*;

/// That the person cleared an ask as it was shown the second time,
/// as the node that saw them clear it sends it across.
fn clearing() -> Value {
    json!({"act": "answer", "want": "ask-1", "raised": 2, "cleared": true, "from": "joel",
           "at": "t"})
}

// His Clear on the laptop, for a session the laptop lists by a stub
// another node told it, stayed on the laptop: its own link's end
// kept it as no pick, so it crossed no link. It now crosses as a
// pick does, the machine its session lives on said on its frame and
// in none of its words.
#[tokio::test]
async fn a_clearing_for_another_machine_crosses_naming_the_machine_on_its_frame() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) = skiff_asking_tern(dir.path(), passing_on()).await;
    let said = said_of(&mut lines, &asks, handed_for_wren(&clearing())).await;
    assert_eq!(
        (said.get("on"), &said["address"], &said["steer"]),
        (Some(&json!("wren")), &json!(ON_WREN), &clearing()),
        "wanted the machine said as the frame's own word, and the clearing's words as the \
         person made it: {said}"
    );
}

// And the end that hears one refused it as no pick, so it reached
// no node. It now hands a clearing to its node as it hands a pick,
// with what only the end knows of it, and writes nothing of it
// here: the node alone vouches it.
#[tokio::test]
async fn a_clearing_for_a_session_this_end_told_a_stub_of_is_handed_to_its_node() {
    let kept = tempfile::tempdir().expect("a folder");
    let mut asks = node_in(kept.path(), Node::Passes);
    let (_end, mut lines, mut writing) = told_of_wren(kept.path()).await;
    let link = (&mut lines, &mut writing);
    let answer = answered_on(link, (7, ON_WREN, &json!("wren")), &clearing()).await;
    assert!(
        matches!(&answer, Ok(Response::Steered { machine, .. }) if machine == "wren"),
        "wanted a clearing for a session living on wren answered as skiff's node answers \
         it: {answer:?}"
    );
    assert_eq!(
        asked_to_pass(&mut asks),
        [
            json!({"from": "tern", "address": ON_WREN, "steer": clearing(), "on": "wren",
                "checked": true, "dialled": false})
        ],
        "wanted skiff's node handed the clearing once, as it crossed"
    );
    assert_eq!(
        written(kept.path()),
        Vec::<String>::new(),
        "wanted nothing of a clearing for wren's session written on skiff"
    );
}

// What an end hands to nobody it says why in one line that ends on
// a way, and the person who pressed Clear reads it: so each says a
// clearing, and sends them to clear again, never to pick.
#[tokio::test]
async fn what_an_end_says_of_a_clearing_it_hands_to_nobody_says_a_clearing() {
    let kept = tempfile::tempdir().expect("a folder");
    let mut asks = node_in(kept.path(), Node::Garbles);
    let (_end, mut lines, mut writing) = told_of_wren(kept.path()).await;
    let link = (&mut lines, &mut writing);
    let answer = answered_on(link, (7, ON_WREN, &json!("gull")), &clearing()).await;
    let untold = "skiff told tern of no session WREN01 living on gull, so it passes no steer \
                  there and writes none here: make the clearing on that machine";
    assert_eq!(
        answer,
        Err(untold.to_owned()),
        "wanted a clearing for a machine skiff told no session of refused as a clearing"
    );
    // The longest an end says of a clearing, at a worker machine's name.
    let worker = "w".repeat(34);
    let at_workers = ["skiff", "tern", "gull"]
        .into_iter()
        .fold(untold.to_owned(), |said, machine| {
            said.replace(machine, &worker)
        });
    assert!(
        at_workers.len() < 240 && at_workers.ends_with(": make the clearing on that machine"),
        "wanted one line under 240 characters at names of 34, its way last: {}",
        at_workers.len()
    );
    let link = (&mut lines, &mut writing);
    let answer = answered_on(link, (8, ON_WREN, &json!("wren")), &clearing()).await;
    let why = answer.expect_err("wanted a clearing answered unreadably refused");
    let said = "skiff's node gave no answer that reads of this clearing, so WREN01 may have \
                been told: look at its row before clearing again, or answer on wren. It \
                said: ";
    assert!(
        why.starts_with(said) && why.len() > said.len() && why.chars().count() <= 240,
        "wanted the clearing refused as one its session may have been told, then why: {why}"
    );
    assert_eq!(
        asked_to_pass(&mut asks).len(),
        1,
        "wanted the node asked once, of the clearing skiff told a stub for"
    );
}

// The last hop is the one any steer its maker checked takes: the
// end on the session's machine has its node mark the clearing by
// the surface said beside it before any of it is written, and the
// session's harness takes a clearing only on a mark that bears
// one. The end reads nothing of what the steer says to do so, and
// a clearing is written as the person made it.
#[tokio::test]
async fn a_clearing_passed_on_by_this_machines_maker_is_marked_by_the_surface_said_beside_it() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let mut asks = node_in(kept.path(), Node::Marks);
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let frame = crossing(7, &clearing(), true, &json!({"surface": "launcher"}));
    let answer = answered((&mut lines, &mut writing), 7, &frame).await;
    assert_eq!(
        surface_answered(&answer),
        Some("launcher"),
        "wanted the answer to name the surface the clearing was marked by"
    );
    let named = held(kept.path());
    let [(name, sum, says)] = named.as_slice() else {
        panic!("wanted the one clearing named into its inbox: {named:?}");
    };
    assert_eq!(
        says,
        &clearing(),
        "wanted the clearing as the person made it"
    );
    assert_eq!(
        asked_to_mark(&mut asks),
        [(
            json!({"from": "tern", "address": TO, "name": name, "sha": sum, "typed": false,
                   "surface": "launcher"}),
            Vec::new()
        )],
        "wanted the node asked once to mark the clearing, by its file's name and sum and \
         the surface said, while no file of it lay in the inbox"
    );
}
