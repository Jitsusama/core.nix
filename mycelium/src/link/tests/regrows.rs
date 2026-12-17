//! A regrow one machine's node asks of another's over their link: the
//! end that hears it hands it to its own node as that machine's, for
//! an end something proved to be the machine it says, and answers
//! what its node answers.
//!
//! A node regrows only the sessions it keeps a line of, so a cell
//! that found a session of another machine gone could only be told
//! to ask there. Each ask is said as the JSON line an end of any
//! build writes, and the node is a stand-in that tells what it was
//! asked.

use super::*;

/// A regrow of `s-harbour` asked for the person as ask 1, and for
/// the cell HARBOR, which runs in the agent fence, as ask 2.
const ASKED: &str = "{\"Regrow\":{\"ask\":1,\"session\":\"s-harbour\",\"by\":\"Person\"}}\n\
                     {\"Regrow\":{\"ask\":2,\"session\":\"s-harbour\",\
                     \"by\":{\"Agent\":\"fence\"},\"asker\":\"HARBOR\"}}\n";

// The end hands a regrow to its node as the machine's that asks it,
// with who asked there as that machine said it, for any end
// something proved to be the machine it says: a machine beside this
// one, the machine that made it, the far end of a line its own dial
// reached. Its node judges again who hands it the ask.
#[tokio::test]
async fn a_regrow_is_handed_to_its_node_for_an_end_something_proved_alone() {
    let answered: Value = serde_json::from_str(BRAKED).expect("what its node answers");
    for (carrier, from) in [
        (Carrier::Sibling, "tern"),
        (Carrier::Maker, "kestrel"),
        (Carrier::Line, "kestrel"),
    ] {
        let (answers, mut asked) = arrivals_asked_after_of_skiff(carrier, ASKED).await;
        assert_eq!(
            answers,
            [answered.clone(), answered.clone()],
            "{carrier:?}: what its node answered goes back as it answered"
        );
        // The two are handed on apart, so in either order.
        asked.sort_by_key(|asked| asked["RegrowFor"]["asker"].is_string());
        assert_eq!(
            asked,
            [
                json!({"RegrowFor": {"from": from, "session": "s-harbour", "by": "Person"}}),
                json!({"RegrowFor": {"from": from, "session": "s-harbour",
                                     "by": {"Agent": "fence"}, "asker": "HARBOR"}}),
            ],
            "{carrier:?}: its node is told which machine asks, and who asked there"
        );
    }
    let before = crate::lines::said().len();
    let (answers, asked) = arrivals_asked_after_of_skiff(Carrier::Unkeyed, ASKED).await;
    let why = "skiff regrows a session for another machine only over a link something \
               proved the other end of, which this one isn't";
    // An end no key proved is refused.
    let said = makers::refused_alike(&answers, &asked, before, why);
    let line = format!(
        "kestrel asked a regrow of a session here, refused: {why}; said once a reason while \
         this link stands"
    );
    assert_eq!(
        said,
        [line],
        "and skiff's log says who was refused, and why, once for the two"
    );
}

// The other end chooses the session it names and the address it says
// asked, and the node says and keeps what it is handed. So an ask
// that names a session past its bound, or an asker that is no
// address, is refused at this end in one fixed line, its node asked
// nothing, and the log says so once while the link stands.
#[tokio::test]
async fn a_regrow_that_names_more_than_its_bound_is_refused_at_the_end() {
    let session = "s".repeat(129);
    let asked = format!(
        "{{\"Regrow\":{{\"ask\":1,\"session\":\"{session}\",\"by\":\"Person\"}}}}\n\
         {{\"Regrow\":{{\"ask\":2,\"session\":\"s-harbour\",\"by\":{{\"Agent\":\"none\"}},\
         \"asker\":\"no address\"}}}}\n"
    );
    let before = crate::lines::said().len();
    let (answers, node_asked) = arrivals_asked_after_of_skiff(Carrier::Maker, &asked).await;
    let why = "skiff takes no regrow that names a session past 128 bytes or an asker that \
               is no address";
    let said = makers::refused_alike(&answers, &node_asked, before, why);
    assert_eq!(said.len(), 1, "said once for the two: {said:?}");
    // At the bound each is handed on as it was.
    let (session, cell) = ("s".repeat(128), "A".repeat(32));
    let asked = format!(
        "{{\"Regrow\":{{\"ask\":1,\"session\":\"{session}\",\"by\":\"Person\"}}}}\n\
         {{\"Regrow\":{{\"ask\":2,\"session\":\"s-harbour\",\"by\":{{\"Agent\":\"none\"}},\
         \"asker\":\"{cell}\"}}}}\n"
    );
    let (_, node_asked) = arrivals_asked_after_of_skiff(Carrier::Maker, &asked).await;
    assert_eq!(node_asked.len(), 2, "one that names no more is handed on");
}

// A worker is asked and asks nothing back, so a session on one, or
// whoever holds its key, regrows no session of the machine that
// reached it: its ask is refused as a worker's, in the end's own
// words. What its node is handed is counted by no case here: the
// node of this rig keeps only a start relayed to it.
#[tokio::test]
async fn a_worker_of_this_machine_is_refused_a_regrow() {
    let dialled = Back {
        carry: None,
        ..Back::ASKED
    };
    let mut link = skiff_linked_back(dialled).await;
    let asked = "{\"Regrow\":{\"ask\":1,\"session\":\"s-harbour\",\"by\":\"Person\"}}\n";
    (link.far.write_all(asked.as_bytes()).await).expect("it asks");

    match started_for(&mut link.lines, &[1]).await.remove(&1) {
        Some(Err(why)) => assert_eq!(
            why, "skiff regrows nothing for a worker of its own: ask it there",
            "in the end's words, not its node's"
        ),
        other => panic!("tern is refused as a worker: {other:?}"),
    }
}

/// The regrow of `s-harbour` skiff's node hands the end of its link
/// with tern as ask 7, for the person, as the line a node writes.
const HANDED: &str =
    "{\"ask\":7,\"asked\":{\"Regrow\":{\"session\":\"s-harbour\",\"by\":\"Person\"}}}";

/// Skiff's end of a link tern dialled, which asks its node what it
/// has to ask of tern and is handed [`HANDED`], tern saying in its
/// hello that it `regrows` only where it does: what skiff's end
/// says, where it is told, and what its node hears back.
async fn skiff_handed_a_regrow(
    kept: &std::path::Path,
    regrows: bool,
) -> (
    FarLines,
    WriteHalf<DuplexStream>,
    mpsc::UnboundedReceiver<Value>,
) {
    let starting = Starting {
        asking: Some(Asking::Dialled),
        ..steering(kept)
    };
    let answers = handing_node(&starting.node, HANDED);
    let (lines, mut far) = skiff_starting(starting, places_in(kept));
    // The word is set in what tern sends, as an end of any build
    // reads it.
    let mut hello = serde_json::to_value(realm("tern").hello()).expect("a hello");
    hello["regrows"] = json!(regrows);
    let hello: Frame = serde_json::from_value(json!({ "Hello": hello })).expect("its hello");
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far, &[hello, have]).await;
    (lines, far, answers)
}

// An end from before the frame skips it as one it can't read, and
// its asker would wait on an answer that never comes, for as long as
// a regrow may take. So an end that never said the word is sent
// none, and the node that asked is told at once, in words that end
// on the way that stands.
#[tokio::test]
async fn a_regrow_is_sent_only_to_an_end_that_says_it_regrows() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far, mut answers) = skiff_handed_a_regrow(dir.path(), false).await;
    let heard = tokio::time::timeout(PATIENCE, answers.recv()).await;
    let from_before = "tern's node is from before a regrow could be asked of it over a link, \
                       so it was asked nothing: ask it there";
    assert_eq!(
        heard.expect("its node is answered"),
        Some(json!({"ask": 7, "reply": {"Err": from_before}})),
        "an end that never said the word answers nothing, so its asker is told here"
    );
    // What skiff says up to its answer to an ask tern makes after
    // is all it said while the regrow was in its hands.
    (far.write_all(b"{\"Stood\":{\"ask\":1}}\n").await).expect("tern asks in its turn");
    let sent = tokio::time::timeout(PATIENCE, async {
        loop {
            let line = lines.next_line().await.expect("the pipe reads");
            let frame: Value =
                serde_json::from_str(&line.expect("skiff says on")).expect("a frame");
            if frame.pointer("/Started/ask") == Some(&json!(1)) {
                return false;
            }
            if frame.get("Regrow").is_some() {
                return true;
            }
        }
    })
    .await
    .expect("skiff answers the ask made after");
    assert!(!sent, "and tern is sent no regrow");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far, mut answers) = skiff_handed_a_regrow(dir.path(), true).await;
    let crossed = tokio::time::timeout(PATIENCE, async {
        loop {
            let line = lines.next_line().await.expect("the pipe reads");
            let frame: Value =
                serde_json::from_str(&line.expect("skiff says on")).expect("a frame");
            if let Some(regrow) = frame.get("Regrow") {
                return regrow.clone();
            }
        }
    })
    .await
    .expect("an end that says the word is asked");
    assert_eq!(
        crossed,
        json!({"ask": crossed["ask"], "session": "s-harbour", "by": "Person"}),
        "the frame names the session and who asked, as the node's line did"
    );
    let kept_none = json!({"Err": "tern keeps no line of a hold that held s-harbour"});
    let reply = json!({"Started": {"ask": crossed["ask"], "reply": kept_none}});
    (far.write_all(format!("{reply}\n").as_bytes()).await).expect("tern answers");
    let heard = tokio::time::timeout(PATIENCE, answers.recv()).await;
    assert_eq!(
        heard.expect("its node is answered"),
        Some(json!({"ask": 7, "reply": kept_none})),
        "and what tern answered is handed to its node as it answered"
    );
}
