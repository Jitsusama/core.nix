//! What crosses the link of the machine that keeps copies of the
//! quests shared with this machine, where it dials this one: this
//! end says its hello, what its machine is and a quest's open view
//! its node asks of that machine, and takes that machine's hello,
//! what it says of its machine and its answer to such an ask.
//!
//! The design row of 10 December 2026, after the change that kept
//! no record of that machine on a room: all else still crossed its
//! link as any machine's, so it was told each session and each
//! message a room holds, what it said of sessions was kept, and
//! what it asked of the room was done as a peer's ask is. It is
//! reached for a quest's open view and nothing else.

use super::dials_in::{Ends, heard_of, machine_of, told_dials_in};
use super::*;

/// The quest skiff asks tern's open view of.
pub(super) const QUEST: &str = "QEST-20261124-SKIFF1";

/// Skiff's end of the link tern dialled, let in by a key a hand
/// pinned to tern whose line says tern keeps copies, at a node told
/// tern's name: on `store`, sharing `shares`, started as `starting`.
pub(super) fn skiff_dialled_by_tern(
    store: Memory,
    shares: Option<Places>,
    starting: Option<Starting>,
) -> Ends {
    told_dials_in(&store, "tern");
    let (near, far_end) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let proven = Proven {
        by: member("skiff"),
        far: "tern".to_owned(),
    };
    let skiff_end = tokio::spawn(async move {
        let end = connection(reading, writing);
        let keyed = membership::KeepsCopies(proven);
        run(store, &keyed, end, shares, starting).await
    });
    let (far_reading, far_writing) = tokio::io::split(far_end);
    (skiff_end, far_reading, far_writing)
}

/// A message `from` said under `id`.
fn word(id: &str, from: &str) -> Value {
    json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "said"})
}

/// Skiff's end of such a link with a node's asks behind it, once
/// tern has said hello and its machine and skiff has said its own:
/// the asks, what skiff says after, and what tern says to it.
pub(super) async fn skiff_asking(
    dir: &std::path::Path,
) -> (starts::Asks, FarLines, WriteHalf<DuplexStream>) {
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..steering(dir)
    };
    let (_skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(Memory::default(), None, Some(starting));
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut far_writing, &[hello, machine_of("tern")]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    (asks, lines, far_writing)
}

/// The record of [`QUEST`] as tern answers it under `ask`, with
/// what its open view reads where `view` is given.
pub(super) fn answered(ask: u64, view: Option<&str>) -> Frame {
    let document = view.map(|view| crate::wire::Document::Said(view.to_owned()));
    let record = json!({"id": QUEST});
    Frame::Started {
        ask,
        reply: Ok(Response::Hypha(Box::new(crate::wire::Hypha {
            record,
            document,
        }))),
    }
}

/// The lines the log said from `before` on that tell of a frame let
/// go.
pub(super) fn let_go_since(before: usize) -> Vec<String> {
    (crate::lines::said()[before..].iter())
        .filter(|line| line.contains("of the kind"))
        .cloned()
        .collect()
}

// The pin of the change before this one held that a session here
// was still told that machine. It is turned over: a session and a
// message held here and a quest given to it are said it by no
// frame.
#[tokio::test]
async fn the_machine_that_dials_in_is_said_a_hello_and_this_machine_and_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    skiff.start_here("WALGIT", json!({"session": "WALGIT"}), true);
    let id = recent(0, "WALGIT", 1);
    skiff.send_here(&id, word(&id, "WALGIT"));
    let given = quests_given_to_tern(dir.path(), &[QUEST]);
    let ends = skiff_dialled_by_tern(skiff, Some(given), None);
    let (kinds, ended) = heard_of(ends, "tern").await;
    assert!(
        ended.is_ok() && kinds.iter().any(|kind| kind == "Machine"),
        "the link came up and skiff said its machine: {kinds:?}, {ended:?}"
    );
    let others: Vec<&String> = (kinds.iter())
        .filter(|kind| !["Hello", "Machine"].contains(&kind.as_str()))
        .collect();
    assert!(
        others.is_empty(),
        "no frame of another kind is said that machine, a session and a message held \
         here and a quest given to it among them: {others:?}"
    );
}

#[tokio::test]
async fn nothing_the_machine_that_dials_in_says_is_taken_but_of_its_machine() {
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(skiff.clone(), None, None);
    let id = recent(0, "PONDIT", 1);
    let said = Frame::Message {
        id: id.clone(),
        body: word(&id, "PONDIT"),
        path: Vec::new(),
    };
    let asked = Frame::Hypha {
        ask: 7,
        quest: QUEST.to_owned(),
        document: None,
        by: "PONDIT".to_owned(),
        reader: hyphae::reader::Reader::default(),
    };
    let hello = Frame::Hello(realm("tern").hello());
    let all = [hello, machine_of("tern"), present("PONDIT"), said, asked];
    says(&mut far_writing, &all).await;
    let mut lines = BufReader::new(far_reading).lines();
    let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let ended = skiff_end.await.expect("skiff's end ran");
    let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
    assert!(
        ended.is_ok() && kinds.contains(&"Machine"),
        "the link came up: {kinds:?}, {ended:?}"
    );
    assert!(
        kinds.iter().all(|kind| ["Hello", "Machine"].contains(kind)),
        "what it asked is answered by no frame: {kinds:?}"
    );
    assert_eq!(
        skiff.messages_put(),
        0,
        "no message it says is laid in the store"
    );
    assert!(!holds(&skiff, "PONDIT"), "and no session it says is kept");
    let let_go = let_go_since(before);
    assert_eq!(
        let_go.len(),
        2,
        "one line for the first and one as it ends: {let_go:?}"
    );
    assert!(
        let_go[0].starts_with(
            "tern, the machine this node is told keeps copies of the hyphae shared with \
             this machine, said a frame of the kind Presence, which is let go unanswered"
        ),
        "the first is said with its kind: {let_go:?}"
    );
    assert!(
        let_go[1].starts_with("tern's link")
            && let_go[1].ends_with("1 of the kind Hypha, 1 of the kind Message"),
        "and the rest are counted by kind as the link ends: {let_go:?}"
    );
}

// The lead's term: what this machine's node asks of that machine,
// but for a quest's open view, is answered here in fixed words
// that end as the node reads a machine not asked.
#[tokio::test]
async fn an_ask_of_the_machine_that_dials_in_is_answered_here_but_for_a_quests_open_view() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (asks, mut lines, mut far_writing) = skiff_asking(dir.path()).await;
    let answered_here = within_patience(asks.update("tern")).await;
    let refused = answered_here.expect("skiff answers the ask itself, at once");
    let refused = refused.err().unwrap_or_default();
    assert!(
        refused.starts_with("tern is the machine this node is told keeps copies")
            && refused.contains("is asked a hypha's open view and nothing else")
            && refused.ends_with(NO_QUEST_ASKED[0]),
        "the asker is told in fixed words, which end as the node reads a machine asked \
         nothing: {refused}"
    );
    let whole = asks.hypha_within("tern", (QUEST, None, "WALGIT"), PATIENCE);
    let whole = match within_patience(whole).await {
        Some(Ok(Err(why))) => why,
        other => panic!("a quest's record alone is answered here too: {other:?}"),
    };
    assert_eq!(whole, refused, "in the same words");
    let view = asks.hypha_within("tern", (QUEST, Some("open"), "WALGIT"), PATIENCE);
    let mut view = std::pin::pin!(view);
    let crossed = tokio::select! {
        biased;
        heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Hypha { .. })) => heard,
        answer = &mut view => panic!("the open view was answered before it crossed: {answer:?}"),
    };
    let Some(Frame::Hypha { ask, document, .. }) = crossed.last() else {
        panic!("a hypha's open view crosses: {crossed:?}");
    };
    assert_eq!(document.as_deref(), Some("open"), "as the view it is");
    says(&mut far_writing, &[answered(*ask, Some("what it reads"))]).await;
    let answer = within_patience(&mut view).await;
    assert!(
        matches!(answer, Some(Ok(Ok(Response::Hypha(_))))),
        "and its answer is handed to its asker: {answer:?}"
    );
}

// The security seat's pin and the link keeper's row: an answer is
// taken only to an ask this end has out, and only where it is a
// quest's record or a refusal. One to no ask was dropped with no
// line, and one of another shape was the asker's to weigh.
#[tokio::test]
async fn an_answer_of_the_machine_that_dials_in_is_taken_only_to_a_view_this_end_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = crate::lines::said().len();
    let (asks, mut lines, mut far_writing) = skiff_asking(dir.path()).await;
    says(&mut far_writing, &[answered(77, None)]).await;
    let view = asks.hypha_within("tern", (QUEST, Some("open"), "WALGIT"), PATIENCE);
    let mut view = std::pin::pin!(view);
    let crossed = tokio::select! {
        biased;
        heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Hypha { .. })) => heard,
        answer = &mut view => panic!("the open view was answered before it crossed: {answer:?}"),
    };
    let Some(Frame::Hypha { ask, .. }) = crossed.last() else {
        panic!("a hypha's open view crosses: {crossed:?}");
    };
    let sessions = Frame::Started {
        ask: *ask,
        reply: Ok(Response::Sessions(Vec::new())),
    };
    says(&mut far_writing, &[sessions]).await;
    let refused = match within_patience(&mut view).await {
        Some(Ok(Err(why))) => why,
        other => panic!("the asker is answered: {other:?}"),
    };
    assert!(
        refused.starts_with(
            "tern answered a hypha's open view asked of it as no hypha is answered, which \
             is let go"
        ),
        "an answer of another shape is let go and its asker told so here: {refused}"
    );
    let let_go = let_go_since(before);
    assert!(
        let_go.first().is_some_and(|line| {
            line.contains("said a frame of the kind Started, which is let go unanswered")
        }),
        "and an answer to no ask this end has out is let go and said: {let_go:?}"
    );
}

// The security seat's third pin: the one word of that machine's
// hello that would change what this end keeps or tells is that its
// way in releases this machine, and its link came in by the one
// kind of key whose word of that stands.
#[tokio::test]
async fn the_machine_that_dials_in_made_nobody_here_whatever_its_hello_says() {
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(Memory::default(), None, None);
    let hello = Hello {
        releases: true,
        ..realm("tern").hello()
    };
    says(&mut far_writing, &[Frame::Hello(hello)]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    let said = crate::lines::said();
    let unsaid: Vec<&String> = (said[before..].iter())
        .filter(|line| line.starts_with("tern says its way in releases this machine"))
        .collect();
    assert_eq!(
        unsaid.len(),
        1,
        "the word is said taken as unsaid: {unsaid:?}"
    );
    assert!(
        unsaid[0].contains("the machine this node is told keeps copies")
            && unsaid[0].contains("it made nobody here"),
        "over that machine's link, whatever it says: {unsaid:?}"
    );
}

/// What skiff says over `lines` up to the next time it says its
/// machine, a keep's, with what that said of it. The link's minutes
/// begin once it has said what it opens with, which this end can't
/// see: so a minute is let by, and another, until it does.
async fn machine_again(lines: &mut FarLines) -> (Vec<Frame>, Option<Value>) {
    let mut heard = Vec::new();
    for _ in 0..300 {
        tokio::time::advance(KEEP_EVERY).await;
        let brief = Duration::from_millis(100);
        let Ok(line) = tokio::time::timeout(brief, lines.next_line()).await else {
            continue;
        };
        let line = line.expect("the pipe reads").expect("the link stands");
        let frame: Frame = serde_json::from_str(&line).expect("a frame");
        if let Frame::Machine(machine) = &frame {
            let said = serde_json::to_value(machine).expect("its facts write");
            heard.push(frame);
            return (heard, Some(said));
        }
        heard.push(frame);
    }
    (heard, None)
}

// What the writer holds back is booked nowhere either, as at the
// end that dials that machine: a line a keep would offer it is
// noted as sent to no machine and kept as held back under no name,
// so the node's word that the line reached nobody stands.
#[tokio::test(start_paused = true)]
async fn a_line_a_keep_offers_is_booked_nowhere_for_the_machine_that_dials_in() {
    let skiff = Memory::default();
    skiff
        .mark_linked("tern", now() - 60 * 60_000)
        .expect("a memory store marks");
    let id = recent(0, "WALGIT", 1);
    let line = json!({"id": id, "from": "WALGIT", "to": ["#harbour"], "text": "said"});
    skiff.send_here(&id, line);
    let (skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(skiff.clone(), None, None);
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    // A keep offers the other end what it lacks and then says this
    // machine again, so by the second such frame the offer has run.
    let (more, again) = machine_again(&mut lines).await;
    assert!(again.is_some(), "a keep says this machine again: {more:?}");
    heard.extend(more);
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let _ = skiff_end.await;
    let others: Vec<&str> = (heard.iter().map(tally::kind))
        .filter(|kind| !["Hello", "Machine"].contains(kind))
        .collect();
    assert!(
        others.is_empty(),
        "a keep's offer says that machine no frame of another kind: {others:?}"
    );
    assert!(
        sent_on(&skiff, &id).is_empty(),
        "the line is noted as sent to no machine: {:?}",
        skiff.far_has(&id)
    );
    assert!(
        skiff.held_back("tern", 0).is_empty(),
        "and none is kept as held back under that machine's name"
    );
}

// No presence is read for that machine, so none is kept as told it
// and what this end says of its machine, which goes by what was
// told, names no cell's talk.
#[tokio::test(start_paused = true)]
async fn what_this_end_says_of_its_machine_names_no_cell_to_the_machine_that_dials_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    skiff.start_here("open", row_on("open", KEPT_OPEN, "An Open Title"), true);
    let measure: starts::Measure = Arc::new(|| {
        let measured = facts::measure("skiff", &facts::Sources::nowhere());
        let mut said = serde_json::to_value(measured).expect("its facts write");
        said["talked"] = json!({"OPEN": 1.5});
        serde_json::from_value(said).expect("a machine")
    });
    let starting = Starting {
        measure: Some(measure),
        ..starting_in(&dir.path().join("node"))
    };
    let (_skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(skiff, None, Some(starting));
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let (heard, again) = machine_again(&mut lines).await;
    let said = again.expect("skiff says its machine again each minute");
    assert!(
        said.get("talked").is_none_or(Value::is_null),
        "no session is kept as told that machine, so no cell's talk is said it: {said} \
         after {heard:?}"
    );
}

// Nor is a presence read for it as its link opens, so the machines
// this end says it links itself are none.
#[tokio::test]
async fn the_machine_that_dials_in_is_said_no_machine_this_one_links() {
    let skiff = Memory::default();
    skiff.mark_worker("wren", true);
    skiff
        .mark_admitted("wren", now() - 1_000)
        .expect("wren's link let in");
    skiff
        .put_presence("wren01", "wren", &wrens_session())
        .expect("wren's session kept");
    let (skiff_end, far_reading, mut far_writing) = skiff_dialled_by_tern(skiff, None, None);
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    assert_eq!(
        heard.last().and_then(links_said),
        Some(Vec::new()),
        "skiff links wren itself and says so to no machine that dials it to keep copies"
    );
}

// The link keeper's row on the design: an end says its machine as
// its link opens and again each minute whether or not the far end
// said what it holds, so letting that word go leaves the far end
// told this machine stands, and its link is not ended as silent.
#[tokio::test(start_paused = true)]
async fn the_machine_that_dials_in_is_said_this_machine_each_minute_whatever_it_says() {
    let (skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(Memory::default(), None, None);
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let first = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let (more, again) = machine_again(&mut lines).await;
    assert!(
        again.is_some(),
        "skiff says its machine as the link opens and again at a keep, to a far end \
         that said its hello and no more: {first:?} then {more:?}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
}

// Our council on the change that let little cross this link
// (000071, two reviewers by two roads): the end that machine dials
// runs apart from its node, and it still marked that it stood apart
// and said so to its node while it said nothing of any line, since
// none crosses. A node reads such an end as a link a line may have
// left over, so for as long as that machine's link stood no sender
// here was told its line reached nobody. No line leaves over that
// link, so its end says nothing of how lines fare and marks nothing.
#[tokio::test]
async fn an_end_apart_the_machine_that_dials_in_reaches_stands_apart_from_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_noting, noted) = watch::channel(Noting::Noted);
    let (hearing, mut heard) = mpsc::unbounded_channel();
    noting_node(dir.path(), noted, hearing);
    let skiff = Memory::default();
    let starting = Starting {
        asking: Some(Asking::Dialled),
        ..steering(dir.path())
    };
    let (skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(skiff.clone(), None, Some(starting));
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut far_writing, &[hello, machine_of("tern")]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    // Past a keep, when an end apart with nothing to say says so
    // (our council, 000072, and the tests' keeper: read at the one
    // instant the link opened, a word said later passed). The
    // clock is stopped here, so the wait costs no time of the day's.
    tokio::time::pause();
    tokio::time::sleep(KEEP_EVERY + Duration::from_secs(5)).await;
    assert_eq!(
        skiff.apart_until(),
        None,
        "no mark is laid that a link stands apart: no line leaves over this one"
    );
    assert!(
        heard.try_recv().is_err(),
        "and its node is said no word of how lines fare"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    assert_eq!(skiff.apart_until(), None, "nor as the link ends");
}

// The same council: a session an earlier link kept here as that
// machine's, one from before the node was told its name, was marked
// out of reach as that link ended and settled by nothing after,
// since this link takes no word of a session and the sweep of
// machines with no record leaves one whose link stands. It is let
// go as the link is let in, and said.
#[tokio::test]
async fn sessions_an_earlier_link_kept_of_the_machine_that_dials_in_are_let_go_as_it_is_let_in() {
    let skiff = Memory::default();
    let lane = json!({"session": "lane-9", "addresses": ["TERN09"]});
    skiff
        .put_presence("lane-9", "tern", &lane)
        .expect("a memory store puts");
    skiff.start_here("WALGIT", json!({"session": "WALGIT"}), true);
    let before = crate::lines::said().len();
    let ends = skiff_dialled_by_tern(skiff.clone(), None, None);
    let (kinds, ended) = heard_of(ends, "tern").await;
    assert!(
        ended.is_ok() && kinds.iter().any(|kind| kind == "Machine"),
        "the link came up and skiff said its machine: {kinds:?}, {ended:?}"
    );
    let kept: Vec<(String, Option<String>)> = (skiff.presences().into_iter())
        .map(|one| (one.session, one.elsewhere))
        .collect();
    assert_eq!(
        kept,
        [("WALGIT".to_owned(), None)],
        "what an earlier link kept as tern's is let go, and this machine's own stands"
    );
    let said: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.contains("an earlier link kept"))
        .cloned()
        .collect();
    assert!(
        said.len() == 1 && said[0].contains("an earlier link kept 1 of tern's sessions here"),
        "and the log says so once, with how many: {said:?}"
    );
}

// The same council: where that machine says a person works at it, a
// room's end said in its log that it sends that machine each line
// its own sessions say, and sent none, since the writer holds each
// back. What that machine says of a person there changes nothing
// this end sends, so nothing is said of it.
#[tokio::test]
async fn a_worker_says_it_sends_the_machine_that_dials_in_no_line_though_a_person_works_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = dir.path().join("worker");
    let skiff = Memory::default();
    told_dials_in(&skiff, "tern");
    let keyed = membership::KeepsCopies(Proven {
        by: member("skiff"),
        far: "tern".to_owned(),
    });
    let before = crate::lines::said().len();
    let (near, pipe) = tokio::io::duplex(1 << 16);
    let shares = (places_in(&machine), |connection| connection);
    let end = end_admitting((&skiff, keyed), near, (&machine, true), shares);
    let (reading, mut writing) = tokio::io::split(pipe);
    let mut lines = BufReader::new(reading).lines();
    let Frame::Machine(mut attended) = machine_of("tern") else {
        panic!("what a machine says of itself is a Machine");
    };
    attended.attended = facts::Attended::ByAPerson;
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut writing, &[hello, Frame::Machine(attended)]).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    writing.shutdown().await.expect("the far end closes");
    heard_until(&mut lines, |_| false).await;
    let ended = end.await.expect("skiff's end ran");
    let said: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.starts_with("skiff sends tern "))
        .cloned()
        .collect();
    assert!(
        ended.is_ok() && said.is_empty(),
        "the log says of no line that it is sent that machine: {said:?}, {ended:?}"
    );
}

// The same council (four findings): the log said how many sessions
// are let go by how many it found, whether or not one went. It
// says how many went, and says those that could not.
#[tokio::test]
async fn a_session_that_cant_be_let_go_is_said_so_and_not_as_let_go() {
    let skiff = Memory::default();
    let lane = json!({"session": "lane-9", "addresses": ["TERN09"]});
    skiff
        .put_presence("lane-9", "tern", &lane)
        .expect("a memory store puts");
    skiff.fail_removes(true);
    let before = crate::lines::said().len();
    let ends = skiff_dialled_by_tern(skiff.clone(), None, None);
    let (kinds, ended) = heard_of(ends, "tern").await;
    assert!(
        ended.is_ok() && kinds.iter().any(|kind| kind == "Machine"),
        "the link came up all the same: {kinds:?}, {ended:?}"
    );
    let said: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.contains("an earlier link kept"))
        .cloned()
        .collect();
    assert!(
        !said.iter().any(|line| line.contains("which are let go")),
        "none went, so none is said let go: {said:?}"
    );
    assert!(
        said.len() == 1
            && said[0].contains("1 of tern's sessions an earlier link kept here can't be let go"),
        "and the one that stands is said: {said:?}"
    );
}

// The tests' keeper's rows on that change: where no session was
// kept as that machine's nothing is said of any, and a session kept
// as another machine's stands as its link is let in.
#[tokio::test]
async fn letting_that_machine_in_says_nothing_of_sessions_where_none_was_kept_as_its_own() {
    let skiff = Memory::default();
    let presence = json!({"session": "wren01", "addresses": []});
    skiff
        .put_presence("wren01", "wren", &presence)
        .expect("a memory store puts");
    let before = crate::lines::said().len();
    let ends = skiff_dialled_by_tern(skiff.clone(), None, None);
    let (kinds, ended) = heard_of(ends, "tern").await;
    assert!(
        ended.is_ok() && kinds.iter().any(|kind| kind == "Machine"),
        "the link came up and skiff said its machine: {kinds:?}, {ended:?}"
    );
    let kept: Vec<(String, Option<String>)> = (skiff.presences().into_iter())
        .map(|one| (one.session, one.elsewhere))
        .collect();
    assert_eq!(
        kept,
        [("wren01".to_owned(), Some("wren".to_owned()))],
        "another machine's session stands"
    );
    let said: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.contains("an earlier link kept"))
        .cloned()
        .collect();
    assert!(said.is_empty(), "and nothing is said of any: {said:?}");
}
