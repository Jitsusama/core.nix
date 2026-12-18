//! A link with the machine that keeps copies of the quests this
//! machine shares: nothing crosses it, either way, but a hello, what
//! an end says of its machine and what it says of a quest.
//!
//! The security seat's row on the change that made that machine
//! (9 December 2026): it is reached to hold what an open view of a
//! quest reads, and was still told each message and each presence
//! this machine holds as any worker is, while what it said of
//! sessions was weighed as a worker's and its own were kept.

use super::*;

/// `made`, as a dial held to a file of keys makes a connection: its
/// far end is the machine that keeps copies, which this node was
/// told is kestrel.
fn held(made: Connection) -> Connection {
    Connection {
        worker: true,
        keeps_copies: Some(dial::Held {
            keys: PathBuf::from("/keys/known"),
            name: "kestrel".to_owned(),
        }),
        ..made
    }
}

/// A message `from` said under `id`.
fn word(id: &str, from: &str) -> Value {
    json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "said"})
}

#[tokio::test]
async fn the_machine_that_keeps_copies_is_said_a_hello_and_this_machine_and_no_more() {
    let skiff = Memory::default();
    skiff.start_here("WALGIT", json!({"session": "WALGIT"}), true);
    let id = recent(0, "WALGIT", 1);
    skiff.send_here(&id, word(&id, "WALGIT"));
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff, held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    // What an end says of its machine as a link opens comes after
    // its `Have`, so all that was said ahead of it is read here.
    let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let _ = skiff_end.await;
    let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
    assert!(
        kinds.contains(&"Machine"),
        "the link came up and skiff said its machine: {kinds:?}"
    );
    let others: Vec<&str> = (kinds.into_iter())
        .filter(|kind| !["Hello", "Machine", "Share"].contains(kind))
        .collect();
    assert!(
        others.is_empty(),
        "no frame of another kind is said that machine, a message and a session held \
         here among them: {others:?}"
    );
}

#[tokio::test]
async fn nothing_the_machine_that_keeps_copies_says_is_taken_but_of_its_machine_and_a_quest() {
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let id = recent(0, "PONDIT", 1);
    let said = Frame::Message {
        id: id.clone(),
        body: word(&id, "PONDIT"),
        path: Vec::new(),
    };
    let hello = Frame::Hello(realm("kestrel").hello());
    let all = [hello, present("PONDIT"), said, present("MARSHY")];
    says(&mut far_writing, &all).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    drop(far_reading);
    assert_eq!(
        skiff.messages_put(),
        0,
        "no message it says is laid in the store"
    );
    assert!(
        !holds(&skiff, "PONDIT") && !holds(&skiff, "MARSHY"),
        "and no session it says is kept"
    );
    let lines = crate::lines::said();
    let let_go: Vec<&String> = (lines[before..].iter())
        .filter(|line| line.contains("of the kind"))
        .collect();
    assert_eq!(
        let_go.len(),
        2,
        "one line for the first and one as it ends: {let_go:?}"
    );
    assert!(
        let_go[0].starts_with("kestrel, the machine that keeps copies")
            && let_go[0].contains("said a frame of the kind Presence, which is let go"),
        "the first is said with its kind: {let_go:?}"
    );
    assert!(
        let_go[1].starts_with("kestrel's link")
            && let_go[1].ends_with("1 of the kind Message, 1 of the kind Presence"),
        "and the rest are counted by kind as the link ends: {let_go:?}"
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

// Our council on the change that cut this link to three kinds
// (000050, F1, F10, F17, F22): the writer answered that a frame it
// held back was written, so a line this end would send that machine
// was noted in the store as sent it, which silenced the node's word
// that the line reached nobody. The test laid here first for that
// proved less than its name (000052, F7, F11, F17, F18): its line
// was in the link's reach only where the link opened in the
// millisecond the line was stamped, and it waited on a keep by a
// clock the link had yet to start. Here the store holds the link
// as one that stood an hour ago, so the line is in reach, and the
// keep is waited for as the link's minutes come. Its first assert
// held before the mend too, the writer holding the frame back; the
// second and third are the mend: taken out, a line is noted as sent
// that machine or kept as held back under its name.
#[tokio::test(start_paused = true)]
async fn a_line_a_keep_offers_is_booked_nowhere_for_the_machine_that_keeps_copies() {
    let skiff = Memory::default();
    skiff
        .mark_linked("kestrel", now() - 60 * 60_000)
        .expect("a memory store marks");
    let id = recent(0, "WALGIT", 1);
    let line = json!({"id": id, "from": "WALGIT", "to": ["#harbour"], "text": "said"});
    skiff.send_here(&id, line);
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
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
        .filter(|kind| !["Hello", "Machine", "Share"].contains(kind))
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
        skiff.held_back("kestrel", 0).is_empty(),
        "and none is kept as held back under that machine's name"
    );
}

// Our council on the change that stopped this end booking what the
// writer holds back (000052, F1, F6), and the keeper of the tests:
// nothing held that no presence is read for that machine, so none
// is kept as told it and what this end says of its machine, which
// goes by what was told, names no cell's talk.
#[tokio::test(start_paused = true)]
async fn what_this_end_says_of_its_machine_names_no_cell_to_the_machine_that_keeps_copies() {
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
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let store = skiff.clone();
    tokio::spawn(async move {
        let made = held(connection(reading, writing));
        run(store, &realm("skiff"), made, None, Some(starting)).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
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

// The same council (F4, F11, F15, F23): the let-go stood behind
// what made a patch whole, so a patch of a session that machine
// never said ended the link, and one it had said was counted as a
// presence, its body kept.
#[tokio::test]
async fn a_patch_the_machine_that_keeps_copies_says_is_let_go_as_a_patch_and_ends_no_link() {
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let patch = |session: &str| Frame::Patch {
        session: session.to_owned(),
        set: serde_json::Map::new(),
        unset: Vec::new(),
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
        started_on: crate::wire::StartedOnSaid::default(),
    };
    let hello = Frame::Hello(realm("kestrel").hello());
    let all = [hello, patch("MARSHY"), present("PONDIT"), patch("PONDIT")];
    says(&mut far_writing, &all).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    drop(far_reading);
    let lines = crate::lines::said();
    // By their own openings, so another line that says a kind
    // breaks nothing here.
    let let_go: Vec<&String> = (lines[before..].iter())
        .filter(|line| {
            line.starts_with("kestrel, the machine that keeps copies")
                || line.starts_with("kestrel's link, that of the machine that keeps copies")
        })
        .collect();
    assert_eq!(
        let_go.len(),
        2,
        "one line for the first and one as it ends: {let_go:?}"
    );
    assert!(
        let_go[0].contains("said a frame of the kind Patch, which is let go"),
        "a patch of a session never said is let go as any other frame: {let_go:?}"
    );
    assert!(
        let_go[1].ends_with("1 of the kind Patch, 1 of the kind Presence"),
        "and one of a session it said is counted as the patch it is: {let_go:?}"
    );
}

// The same council (F2, F16, F21) and the security seat's row of
// that day: an ask this machine's node put to that link by name was
// held back at the writer and its asker told it was written, so it
// waited for an answer that could not come.
#[tokio::test]
async fn an_ask_of_the_machine_that_keeps_copies_is_answered_here_that_it_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..steering(dir.path())
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff_end = tokio::spawn(async move {
        let made = held(connection(reading, writing));
        run(
            Memory::default(),
            &realm("skiff"),
            made,
            None,
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let answered = within_patience(asks.update("kestrel")).await;
    let refused = answered.expect("skiff answers the ask itself, at once");
    let refused = refused.err().unwrap_or_default();
    assert!(
        refused.starts_with("kestrel is the machine that keeps copies")
            && refused.contains("is asked nothing"),
        "the asker is told in words that nothing is asked of it: {refused}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
}

// Our council on the change that answered such an ask at this end
// (000052, F2, F9, F13, F19, F20): the check for an old hello ran
// ahead of the new refusal, so which refusal an asker heard was
// that machine's to choose by what its hello said it carries, and
// the refusal's last words were none this machine's node reads as
// written at its own end, so a quest's ask counted that machine as
// asked and refused.
#[tokio::test]
async fn an_ask_is_refused_as_of_the_machine_that_keeps_copies_whatever_its_hello_carries() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..steering(dir.path())
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff_end = tokio::spawn(async move {
        let made = held(connection(reading, writing));
        run(
            Memory::default(),
            &realm("skiff"),
            made,
            None,
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut hello = realm("kestrel").hello();
    hello.updates = false;
    says(&mut far_writing, &[Frame::Hello(hello)]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let answered = within_patience(asks.update("kestrel")).await;
    let refused = answered.expect("skiff answers the ask itself, at once");
    let refused = refused.err().unwrap_or_default();
    assert!(
        refused.starts_with("kestrel is the machine that keeps copies")
            && refused.ends_with(NO_QUEST_ASKED[0]),
        "the asker is told that machine is asked nothing, in the last words the node \
         reads as its own link's, though its hello says it takes no such ask: {refused}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
}

// The keeper of the link's row on that change, and our council
// (000052, F3, F10, F14, F21): no presence is read for that machine
// once its link is open, so the machines this end said it links
// itself stood as read at the opening for the link's life, said
// again each minute.
#[tokio::test]
async fn the_machine_that_keeps_copies_is_said_no_machine_this_one_links() {
    let skiff = Memory::default();
    skiff.mark_worker("wren", true);
    skiff
        .mark_admitted("wren", now() - 1_000)
        .expect("wren's link let in");
    skiff
        .put_presence("wren01", "wren", &wrens_session())
        .expect("wren's session kept");
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff, held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    assert_eq!(
        heard.last().and_then(links_said),
        Some(Vec::new()),
        "skiff links wren itself and says so to no machine that keeps copies"
    );
}

/// What kestrel says its machine is, as measured now.
fn kestrels_machine() -> Frame {
    Frame::Machine(Box::new(facts::measure(
        "kestrel",
        &facts::Sources::nowhere(),
    )))
}

/// The machines `store` holds a record of, by name.
fn machines_kept(store: &Memory) -> Vec<String> {
    (store.machines().into_iter()).map(|one| one.name).collect()
}

// The security seat on the change that had that machine asked
// nothing, and our council on it (000054, F15, F19): what it said
// of its machine was put in the store as a machine ready for work,
// and the node hands every record there to placement and to
// carries, so work could be placed on it and a session carried to
// it, each to be refused only once asked.
#[tokio::test]
async fn what_the_machine_that_keeps_copies_says_of_its_machine_is_kept_in_no_record() {
    let skiff = Memory::default();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let hello = Frame::Hello(realm("kestrel").hello());
    says(&mut far_writing, &[hello, kestrels_machine()]).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    drop(far_reading);
    let kept = machines_kept(&skiff);
    assert!(
        !kept.iter().any(|name| name == "kestrel"),
        "no record is kept of it for placement or a carry to judge: {kept:?}"
    );
}

// Beside the one above, so it is seen to say a machine an end
// keeps: the same words over a link that is no held dial's.
#[tokio::test]
async fn what_any_other_machine_says_of_its_machine_is_kept_as_ever() {
    let skiff = Memory::default();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), |made| made, None);
    let hello = Frame::Hello(realm("kestrel").hello());
    says(&mut far_writing, &[hello, kestrels_machine()]).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    drop(far_reading);
    let kept = machines_kept(&skiff);
    assert!(
        kept.iter().any(|name| name == "kestrel"),
        "a record of it is kept, as of any machine that links: {kept:?}"
    );
}

// The security seat's rows on the machine that keeps copies (9
// December 2026): the dial held to a file of keys pinned no name, so
// its far end, or whoever held a key in that file, was let in under
// whichever name it said. Skiff is told that machine is kestrel, so
// a far end of that dial that says it is osprey is refused, having
// been said skiff's hello and nothing more, and no record of either
// name is made or moved.
#[tokio::test]
async fn the_held_dials_far_end_that_says_another_name_than_this_node_was_told_is_refused() {
    let skiff = Memory::default();
    let mut left = facts::measure("osprey", &facts::Sources::nowhere());
    left.state = Readiness::Unreachable;
    skiff.put_machine(&left).expect("a memory store keeps");
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    says(&mut far_writing, &[Frame::Hello(realm("osprey").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    // A link let in says this machine; one refused ends, which this
    // reads as the pipe's end.
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let ended = skiff_end.await.expect("skiff's end ran");
    let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
    assert_eq!(
        kinds,
        ["Hello"],
        "it is said skiff's hello and nothing more"
    );
    let why = ended.err().map(|refused| refused.to_string());
    let why = why.expect("the link is refused");
    assert!(
        why.contains("said hello as osprey") && why.contains("is kestrel"),
        "saying the name it said and the name skiff was told: {why}"
    );
    assert!(
        (skiff.link_refused("kestrel")).is_some_and(|kept| kept.contains("said hello as osprey")),
        "which is kept as why the link of the machine skiff was told of was refused"
    );
    assert_eq!(
        (skiff.admitted_at("osprey"), skiff.admitted_at("kestrel")),
        (None, None),
        "no link is let in under either name"
    );
    let kept: Vec<(String, Readiness)> = (skiff.machines().into_iter())
        .map(|one| (one.name, one.state))
        .collect();
    assert_eq!(
        kept,
        [("osprey".to_owned(), Readiness::Unreachable)],
        "and no record is made, nor the one an earlier link left moved"
    );
}

// Our council on the change that kept no record of that machine
// (000056, eleven findings) and the keeper of the link's code: a
// record an earlier link left of its name stood for the life of
// the link. Left out of reach, health and a start naming it read a
// linked machine as one no link reaches; left ready, by an older
// build's put, work could be placed on it by facts nothing renews.
// So it is taken away as the link is let in, by the name this node
// was told and no far end's word, and the log says so once.
#[tokio::test]
async fn a_record_an_earlier_link_left_of_the_machine_that_keeps_copies_is_taken_away() {
    for left in [Readiness::Ready, Readiness::Unreachable] {
        let skiff = Memory::default();
        let mut before = facts::measure("kestrel", &facts::Sources::nowhere());
        before.state = left;
        skiff
            .put_machine(&before)
            .expect("kept as an earlier link left it");
        let other = facts::measure("wren", &facts::Sources::nowhere());
        skiff.put_machine(&other).expect("kept as any machine's is");
        let said = crate::lines::said().len();
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
        says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
        // Skiff says its machine once the link is let in and open, so
        // what letting it in made of the record is read while it stands.
        let mut lines = BufReader::new(far_reading).lines();
        let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
        assert!(
            matches!(heard.last(), Some(Frame::Machine(_))),
            "the link came up and skiff said its machine: {heard:?}"
        );
        assert_eq!(
            machines_kept(&skiff),
            ["wren"],
            "while the link stands no record of that name is kept, one left {left:?} among \
             them, and any other machine's stands"
        );
        says(&mut far_writing, &[kestrels_machine()]).await;
        far_writing.shutdown().await.expect("the far end closes");
        let _ = skiff_end.await;
        assert_eq!(
            machines_kept(&skiff),
            ["wren"],
            "nor once it has said its machine and its link has ended"
        );
        let lines = crate::lines::said();
        let taken: Vec<&String> = (lines[said..].iter())
            .filter(|line| line.starts_with("the record an earlier link left of kestrel"))
            .collect();
        assert_eq!(taken.len(), 1, "and the log says so once: {taken:?}");
    }
}

// Our council on the change that held that machine to the name the
// node was told (000058, four reviewers): the name was asked after
// the hello was admitted, and a hello this end refuses for itself,
// as one of another realm, was refused first, with why kept under
// the name the far end said and a record of that name that read
// stopped put out of reach. So whoever held a key in the file still
// wrote under a name of its choosing. The name is asked first.
#[tokio::test]
async fn the_held_dials_far_end_is_asked_its_name_ahead_of_all_else_its_hello_is_held_to() {
    let skiff = Memory::default();
    let mut stopped = facts::measure("osprey", &facts::Sources::nowhere());
    stopped.state = Readiness::Stopped;
    skiff.put_machine(&stopped).expect("a memory store keeps");
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let elsewhere = Whole(Realm {
        name: "play".to_owned(),
        machine: "osprey".to_owned(),
    });
    says(&mut far_writing, &[Frame::Hello(elsewhere.hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    // A link let in says this machine; one refused ends, which this
    // reads as the pipe's end.
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let ended = skiff_end.await.expect("skiff's end ran");
    let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
    assert_eq!(kinds, ["Hello"], "it is said skiff's hello and no more");
    assert!(ended.is_err(), "the link is refused");
    assert_eq!(
        skiff.link_refused("osprey"),
        None,
        "nothing is kept under the name the far end said"
    );
    assert!(
        (skiff.link_refused("kestrel")).is_some_and(|kept| kept.contains("said hello as osprey")),
        "why is kept under the name skiff was told, saying the name it said"
    );
    let kept: Vec<(String, Readiness)> = (skiff.machines().into_iter())
        .map(|one| (one.name, one.state))
        .collect();
    assert_eq!(
        kept,
        [("osprey".to_owned(), Readiness::Stopped)],
        "and the record of the name it said is not moved"
    );
}

// A record that can't be taken away, as where the store refuses the
// write: the link is worth more than the record, so it is let in
// all the same, the record stands as it was left, and the log says
// so once (our council on this change, 000059, four reviewers, and
// the keeper of the tests).
#[tokio::test]
async fn a_record_that_cant_be_taken_away_is_said_and_the_link_is_let_in_all_the_same() {
    let skiff = Memory::default();
    let mut before = facts::measure("kestrel", &facts::Sources::nowhere());
    before.state = Readiness::Unreachable;
    skiff
        .put_machine(&before)
        .expect("kept as an earlier link left it");
    skiff.fail_machines(true);
    let said = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    assert!(
        matches!(heard.last(), Some(Frame::Machine(_))),
        "the link came up and skiff said its machine: {heard:?}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    skiff.fail_machines(false);
    assert_eq!(
        machines_kept(&skiff),
        ["kestrel"],
        "the record stands as it was left"
    );
    let lines = crate::lines::said();
    let unmoved: Vec<&String> = (lines[said..].iter())
        .filter(|line| line.starts_with("the record an earlier link left of kestrel can't be"))
        .collect();
    assert_eq!(unmoved.len(), 1, "and the log says so once: {unmoved:?}");
}

// Beside it: where no earlier link left a record there is none to
// take away, and the log says nothing of one.
#[tokio::test]
async fn no_record_is_said_taken_away_where_no_earlier_link_left_one() {
    let skiff = Memory::default();
    let said = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    assert!(
        matches!(heard.last(), Some(Frame::Machine(_))),
        "the link came up and skiff said its machine: {heard:?}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    let lines = crate::lines::said();
    assert!(
        !(lines[said..].iter()).any(|line| line.starts_with("the record an earlier link left")),
        "nothing is said of a record there never was"
    );
}

// And beside the test that the name is asked first: a far end that
// says the name this node was told and is refused for itself, as
// one of another realm, is refused under that name, which is the
// node's own word.
#[tokio::test]
async fn a_far_end_that_says_the_told_name_and_is_refused_for_itself_is_refused_under_it() {
    let skiff = Memory::default();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let elsewhere = Whole(Realm {
        name: "play".to_owned(),
        machine: "kestrel".to_owned(),
    });
    says(&mut far_writing, &[Frame::Hello(elsewhere.hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let ended = skiff_end.await.expect("skiff's end ran");
    let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
    assert_eq!(kinds, ["Hello"], "it is said skiff's hello and no more");
    assert!(ended.is_err(), "the link is refused");
    assert!(
        (skiff.link_refused("kestrel")).is_some_and(|kept| kept.contains("realm play")),
        "why is kept under the name skiff was told, in the words of what refused it"
    );
}

// Our council on the change that let such sessions go where that
// machine dials this node (000072, two findings) and the link's
// keeper: the end that dials that machine let none go, so a session
// an earlier plain link kept as that machine's stayed listed, out
// of reach, for as long as this link stood. Each is let go as the
// link is let in, and another machine's stands.
#[tokio::test]
async fn sessions_an_earlier_link_kept_of_the_machine_that_keeps_copies_are_let_go() {
    let skiff = Memory::default();
    for (session, machine) in [
        ("lane-8", "kestrel"),
        ("lane-9", "kestrel"),
        ("wren01", "wren"),
    ] {
        let presence = json!({"session": session, "addresses": []});
        skiff
            .put_presence(session, machine, &presence)
            .expect("a memory store puts");
    }
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let mut kept: Vec<(String, Option<String>)> = (skiff.presences().into_iter())
        .map(|one| (one.session, one.elsewhere))
        .collect();
    kept.sort();
    assert_eq!(
        kept,
        [("wren01".to_owned(), Some("wren".to_owned()))],
        "while the link stands none of that machine's is kept, and another machine's is"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    let said: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.contains("an earlier link kept"))
        .cloned()
        .collect();
    assert!(
        said.len() == 1 && said[0].contains("an earlier link kept 2 of kestrel's sessions here"),
        "and the log says so once, with how many: {said:?}"
    );
}
