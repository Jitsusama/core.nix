//! A session's entries asked over a link: the end of a machine's link hands
//! the ask to its own node, for the machine at the link's other end, and
//! says back what that node's reader says, a piece at a time and no faster
//! than its asker takes them.
//!
//! The person's portal shows a session's history as a page, and the
//! node where the person works reads no log of a session that runs
//! on a machine. Until these no frame of a link carried the ask, so a
//! machine's session had no page.
//!
//! Each frame is said and read here as its words, as an end of any
//! build reads them.

use super::*;

mod as_session;
mod dialled;
mod looser;

/// What a node answers an ask for entries it takes: that its
/// reader reads them here.
const ENTERING: &str = "{\"Ok\":{\"Entering\":{\"machine\":\"skiff\"}}}";

/// The most letters of a reader's bytes one frame carries: those
/// of [`crate::run::PIECE`] bytes in base64.
const MOST: usize = crate::run::PIECE.div_ceil(3) * 4;

/// A piece of what a reader wrote, `letters` in base64, as a node
/// says it.
fn out(letters: &str) -> String {
    json!({ "Out": letters }).to_string()
}

/// Skiff, a machine kestrel made, with its link and its node.
struct Skiff {
    /// What skiff's end says.
    lines: FarLines,
    /// Where skiff's end is told.
    far: WriteHalf<DuplexStream>,
    /// Each ask for entries its node was put, as JSON.
    asks: mpsc::UnboundedReceiver<Value>,
    /// Told once for each asker that hung up on its node.
    left: mpsc::UnboundedReceiver<()>,
    _dir: tempfile::TempDir,
}

/// A node at `socket` that answers each ask for entries with
/// `says`, a line each, and then, where it `waits`, waits for its
/// asker to hang up and tells that it did; where it doesn't, it
/// hangs up itself. It tells of each such ask, and refuses any
/// other, as the one by which a link asks to carry.
fn reading_node(
    socket: &std::path::Path,
    says: Vec<String>,
    waits: bool,
) -> (mpsc::UnboundedReceiver<Value>, mpsc::UnboundedReceiver<()>) {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    let (hung_up, left) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (says, heard, hung_up) = (says.clone(), heard.clone(), hung_up.clone());
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(line)) = lines.next_line().await else {
                    return;
                };
                let asked: Value = serde_json::from_str(&line).expect("a request is JSON");
                if asked.get("EntriesFor").is_none() && asked.get("EntriesAs").is_none() {
                    let refused = b"{\"Err\":\"it answers entries alone\"}\n";
                    let _ = writing.write_all(refused).await;
                    return;
                }
                let _ = heard.send(asked);
                for line in says {
                    if writing
                        .write_all(format!("{line}\n").as_bytes())
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                if waits {
                    let _ = lines.next_line().await;
                    let _ = hung_up.send(());
                }
            });
        }
    });
    (asks, left)
}

/// Skiff, its link opened by `carrier` as that one opens it, and
/// its node a [`reading_node`] that answers `says` and `waits` or
/// not.
async fn skiff_reading(carrier: Carrier, says: Vec<String>, waits: bool) -> Skiff {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let (asks, left) = reading_node(&starting.node, says, waits);
    let (lines, far) = skiff_opened_by(carrier, &kept, starting).await;
    Skiff {
        lines,
        far,
        asks,
        left,
        _dir: dir,
    }
}

impl Skiff {
    /// Tells skiff's end `frame`, as its words.
    async fn hears(&mut self, frame: &Value) {
        self.far
            .write_all(format!("{frame}\n").as_bytes())
            .await
            .expect("the far end speaks");
    }

    /// Asks skiff's end, as `ask`, for the entries of the session
    /// `s1`.
    async fn asked(&mut self, ask: u64) {
        self.hears(&json!({"Entries": {"ask": ask, "asked": {"session": "s1"}}}))
            .await;
    }

    /// Asks skiff's end, as `ask`, to follow the entries of the
    /// session `s1`.
    async fn asked_to_follow(&mut self, ask: u64) {
        let asked = json!({"session": "s1", "follow": true});
        self.hears(&json!({"Entries": {"ask": ask, "asked": asked}}))
            .await;
    }

    /// The next `many` asks for entries skiff's node is put, as how
    /// many of them follow and how many don't: each is put by a
    /// connection of its own, so they come in no order.
    async fn node_asked_next(&mut self, many: usize) -> (usize, usize) {
        let (mut follow, mut read) = (0, 0);
        for nth in 0..many {
            let asked = tokio::time::timeout(PATIENCE, self.asks.recv())
                .await
                .unwrap_or_else(|_| panic!("its node is put ask {nth} of {many}"))
                .expect("the node tells");
            if asked == for_machine("kestrel", true) {
                read += 1;
            } else {
                assert_eq!(asked, to_follow_for("kestrel"), "ask {nth} its node is put");
                follow += 1;
            }
        }
        (follow, read)
    }

    /// The next skiff's end says of entries: for which ask, and
    /// what, as JSON.
    async fn entered(&mut self) -> (u64, Value) {
        let lines = &mut self.lines;
        let next = async {
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let line = line.expect("skiff's end says more");
                let said: Value = serde_json::from_str(&line).expect("a frame is JSON");
                if let Some(entered) = said.get("Entered") {
                    let ask = entered["ask"].as_u64().expect("its ask");
                    return (ask, entered["entered"].clone());
                }
            }
        };
        tokio::time::timeout(PATIENCE, next)
            .await
            .expect("skiff's end says what was entered")
    }

    /// All skiff's end says of the entries asked as `ask`, to their
    /// end, nothing else of entries said meanwhile.
    async fn entered_to_the_end(&mut self, ask: u64) -> Vec<Value> {
        let mut said = Vec::new();
        loop {
            let (of, entered) = self.entered().await;
            assert_eq!(of, ask, "said of the ask that began them: {entered}");
            let ends = entered.get("Out").is_none();
            said.push(entered);
            if ends {
                return said;
            }
        }
    }

    /// Each ask for entries skiff's node has been put by now.
    fn node_asked(&mut self) -> Vec<Value> {
        std::iter::from_fn(|| self.asks.try_recv().ok()).collect()
    }
}

/// An ask for entries as skiff's node is put it for `from`, said
/// `made` where its end vouches that machine made skiff.
fn for_machine(from: &str, made: bool) -> Value {
    let mut asked = json!({"EntriesFor": {
        "from": from, "asked": {"session": "s1"}, "proven": true,
    }});
    if made {
        asked["EntriesFor"]["made"] = json!(true);
    }
    asked
}

/// An ask to follow as skiff's node is put it for `from`, the
/// machine that made skiff.
fn to_follow_for(from: &str) -> Value {
    let mut asked = for_machine(from, true);
    asked["EntriesFor"]["asked"]["follow"] = json!(true);
    asked
}

/// The lines this test's thread said of entries refused since line
/// `before`.
fn said_refused(before: usize) -> Vec<String> {
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.contains(" for a session's entries, refused: "))
        .collect()
}

#[tokio::test]
async fn an_end_says_in_its_hello_that_it_answers_entries() {
    let mut skiff = skiff_reading(Carrier::Maker, Vec::new(), false).await;
    let hello = async {
        loop {
            let line = skiff.lines.next_line().await.expect("the pipe reads");
            let said: Value =
                serde_json::from_str(&line.expect("skiff's end speaks")).expect("a frame is JSON");
            if let Some(hello) = said.get("Hello") {
                return hello.clone();
            }
        }
    };
    let hello = tokio::time::timeout(PATIENCE, hello)
        .await
        .expect("it says hello");
    assert_eq!(
        hello["entries"],
        json!(true),
        "so an end is asked for entries only where it would answer: {hello}"
    );
}

#[tokio::test]
async fn entries_the_machine_that_made_this_one_asks_are_read_by_its_node_and_said_back() {
    let says = vec![
        ENTERING.to_owned(),
        out("b25l"),
        out("dHdv"),
        "\"Ended\"".to_owned(),
    ];
    let mut skiff = skiff_reading(Carrier::Maker, says, false).await;
    skiff
        .hears(&json!({"Entries": {"ask": 7, "asked": {"session": "s1", "after": "e4"}}}))
        .await;
    assert_eq!(
        skiff.entered_to_the_end(7).await,
        [
            json!({"Out": "b25l"}),
            json!({"Out": "dHdv"}),
            json!("Ended")
        ],
        "what its node's reader said goes back as it said it, its end last"
    );
    assert_eq!(
        skiff.node_asked(),
        [json!({"EntriesFor": {
            "from": "kestrel",
            "asked": {"session": "s1", "after": "e4"},
            "proven": true,
            "made": true,
        }})],
        "its node is asked once, for the machine at the link's other end, as the link \
         proved that machine and the record names it"
    );
}

// A page of a log, asked from its end back: how many of the last
// entries, before which and how light are words of the ask, and
// an end hands its node each as the other end said it, so the
// reader there is asked for no more than the page.
#[tokio::test]
async fn a_page_of_entries_the_other_end_asks_goes_to_its_node_as_that_end_said_it() {
    let says = vec![ENTERING.to_owned(), "\"Ended\"".to_owned()];
    let mut skiff = skiff_reading(Carrier::Maker, says, false).await;
    let asked = json!({"session": "s1", "last": 50, "before": "e9", "lean": true});
    skiff
        .hears(&json!({"Entries": {"ask": 7, "asked": asked}}))
        .await;
    assert_eq!(
        skiff.entered_to_the_end(7).await,
        [json!("Ended")],
        "its node's answer goes back"
    );
    assert_eq!(
        skiff.node_asked(),
        [json!({"EntriesFor": {
            "from": "kestrel",
            "asked": asked,
            "proven": true,
            "made": true,
        }})],
        "its node is asked for the page, each word of it as the other end said it"
    );
}

#[tokio::test]
async fn no_more_of_a_sessions_entries_are_said_than_a_window_past_what_their_asker_took() {
    let mut says = vec![ENTERING.to_owned()];
    says.extend(vec![out("b25l"); runs::RUN_WINDOW + 2]);
    let mut skiff = skiff_reading(Carrier::Maker, says, true).await;
    skiff.asked(1).await;
    for piece in 0..runs::RUN_WINDOW {
        assert_eq!(
            skiff.entered().await,
            (1, json!({"Out": "b25l"})),
            "piece {piece} of the first ask"
        );
    }
    // A second ask's pieces are all that come while the first's
    // asker takes none.
    skiff.asked(2).await;
    for piece in 0..runs::RUN_WINDOW {
        assert_eq!(
            skiff.entered().await,
            (2, json!({"Out": "b25l"})),
            "piece {piece} of the second ask, and no more of the first meanwhile"
        );
    }
    for taken in 0..2 {
        skiff.hears(&json!({"Taken": {"ask": 1}})).await;
        assert_eq!(
            skiff.entered().await,
            (1, json!({"Out": "b25l"})),
            "one more for the piece its asker took, taking {taken}"
        );
    }
}

#[tokio::test]
async fn a_third_ask_for_entries_at_once_is_refused_until_one_is_let_go() {
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    skiff.asked(1).await;
    skiff.asked(2).await;
    skiff.asked(3).await;
    assert_eq!(
        skiff.entered().await,
        (
            3,
            json!({"Failed":
                "skiff answers 2 asks for a session's entries over one link at once, the \
                 most: ask again once one has ended"
            })
        ),
        "the third is refused at once, saying how many, and held to wait for nothing"
    );
    for which in ["first", "second"] {
        let asked = tokio::time::timeout(PATIENCE, skiff.asks.recv())
            .await
            .expect("its node is asked");
        assert_eq!(
            asked,
            Some(for_machine("kestrel", true)),
            "the {which} is put to its node"
        );
    }
    assert_eq!(
        skiff.node_asked(),
        [Value::Null; 0],
        "and the third never is"
    );
    skiff.hears(&json!({"Unentries": {"ask": 1}})).await;
    tokio::time::timeout(PATIENCE, skiff.left.recv())
        .await
        .expect("its end hangs up on its node")
        .expect("the node tells");
    // Its turn is another's from then.
    skiff.asked(4).await;
    let asked = tokio::time::timeout(PATIENCE, skiff.asks.recv())
        .await
        .expect("its node is asked again");
    assert_eq!(asked, Some(for_machine("kestrel", true)));
}

#[tokio::test]
async fn follows_that_stand_leave_both_turns_of_a_read_free() {
    // Proves a follow takes none of the turns a read has: with two
    // that stand, two reads are put to the node all the same, and
    // the third read is the one refused, in the reads' own words.
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    skiff.asked_to_follow(1).await;
    skiff.asked_to_follow(2).await;
    skiff.asked(3).await;
    skiff.asked(4).await;
    skiff.asked(5).await;
    assert_eq!(
        skiff.entered().await,
        (
            5,
            json!({"Failed":
                "skiff answers 2 asks for a session's entries over one link at once, the \
                 most: ask again once one has ended"
            })
        ),
        "the first of them refused is the third read, in the words of the reads' count"
    );
    assert_eq!(
        skiff.node_asked_next(4).await,
        (2, 2),
        "how many follows and how many reads its node was put"
    );
    assert_eq!(
        skiff.node_asked(),
        [Value::Null; 0],
        "and the third read never is"
    );
}

#[tokio::test]
async fn a_ninth_follow_at_once_is_refused_until_one_is_let_go() {
    // Proves follows are counted over one link, eight of them, and
    // that one past it is refused at once in words that say what
    // its asker does, its node put nothing for it.
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    for ask in 1..=9 {
        skiff.asked_to_follow(ask).await;
    }
    assert_eq!(
        skiff.entered().await,
        (
            9,
            json!({"Failed":
                "skiff answers 8 asks to follow a session's entries over one link at once, \
                 the most: ask without following, and follow again once one has ended"
            })
        ),
        "the first of them refused is the ninth, saying how many and what to ask"
    );
    assert_eq!(
        skiff.node_asked_next(8).await,
        (8, 0),
        "how many follows and how many reads its node was put"
    );
    assert_eq!(
        skiff.node_asked(),
        [Value::Null; 0],
        "and the ninth never is"
    );
    skiff.hears(&json!({"Unentries": {"ask": 1}})).await;
    tokio::time::timeout(PATIENCE, skiff.left.recv())
        .await
        .expect("its end hangs up on its node")
        .expect("the node tells");
    // Its turn is another follow's from then.
    skiff.asked_to_follow(10).await;
    assert_eq!(
        skiff.node_asked_next(1).await,
        (1, 0),
        "a follow asked once one was let go is put to its node"
    );
}

#[tokio::test]
async fn eight_follows_that_stand_refuse_no_read() {
    // Proves the follows' count full leaves the reads' count as it
    // was: both reads are put to the node, and no ask is refused.
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    for ask in 1..=8 {
        skiff.asked_to_follow(ask).await;
    }
    skiff.asked(9).await;
    skiff.asked(10).await;
    assert_eq!(
        skiff.node_asked_next(10).await,
        (8, 2),
        "how many follows and how many reads its node was put"
    );
}

#[tokio::test]
async fn reads_that_stand_cost_no_follow_its_turn() {
    // Proves the follows' count is of follows alone: with both
    // reads' turns taken, eight follows are put to the node, and the
    // one refused is the ninth follow, in the follows' own words.
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    skiff.asked(1).await;
    skiff.asked(2).await;
    for ask in 3..=11 {
        skiff.asked_to_follow(ask).await;
    }
    assert_eq!(
        skiff.entered().await,
        (
            11,
            json!({"Failed":
                "skiff answers 8 asks to follow a session's entries over one link at once, \
                 the most: ask without following, and follow again once one has ended"
            })
        ),
        "the first of them refused is the ninth follow, in the words of the follows' count"
    );
    assert_eq!(
        skiff.node_asked_next(10).await,
        (8, 2),
        "how many follows and how many reads its node was put"
    );
}

#[tokio::test]
async fn a_follow_its_node_cut_gives_its_turn_to_the_next() {
    // Proves a follow's turn is free again as its node ends it,
    // with no word from its asker: a follow over a link is cut by
    // its node and asked again for as long as its page stays open,
    // so one more than the follows' count, cut one after another,
    // are each put to the node. An end's count of follows is its
    // node's count of those made over links, which is read here.
    let cut = json!({"Cut": {"why": "followed for 300 s: ask again"}});
    let says = vec![ENTERING.to_owned(), cut.to_string()];
    let mut skiff = skiff_reading(Carrier::Maker, says, false).await;
    let many = crate::node::entries_bounds::FOLLOWS_AFAR_AT_ONCE + 1;
    for ask in (1..).take(many) {
        skiff.asked_to_follow(ask).await;
        assert_eq!(
            skiff.entered().await,
            (ask, cut.clone()),
            "what skiff's end says of follow {ask}, the others before it cut"
        );
    }
    assert_eq!(
        skiff.node_asked_next(many).await,
        (many, 0),
        "how many follows and how many reads its node was put"
    );
}

#[tokio::test]
async fn a_follow_ends_at_its_node_as_its_link_ends() {
    // Proves a follow that stands holds its reader no longer than
    // its link does: as the other end goes, this end hangs up on
    // its node, which ends the reader there.
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    skiff.asked_to_follow(1).await;
    assert_eq!(
        skiff.node_asked_next(1).await,
        (1, 0),
        "the follow is put to its node"
    );
    skiff.far.shutdown().await.expect("the far end hangs up");
    tokio::time::timeout(PATIENCE, skiff.left.recv())
        .await
        .expect("its end hangs up on its node as its link ends")
        .expect("the node tells");
}

/// A follow of `session`'s entries, as a node asks one of a link.
fn a_follow_of(session: &str) -> crate::wire::Entries {
    serde_json::from_value(json!({"session": session, "follow": true})).expect("entries asked")
}

#[tokio::test]
async fn entries_whose_asker_left_before_its_link_took_them_are_asked_of_nobody() {
    // An asker gives up on a link that takes too long to answer it,
    // and what it asked waits on in the link's loop. Said to the
    // other end all the same, it started a reader there that
    // nobody read, which held a turn until its let-go crossed
    // behind it.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) =
        skiff_asking_tern(dir.path(), realm("tern").hello()).await;
    {
        let mut left = Box::pin(asks.entries("tern", a_follow_of("left-1"), None));
        let mut nobody = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(
            left.as_mut().poll(&mut nobody).is_pending(),
            "the ask is put to the link, whose answer it waits on"
        );
    }
    let by = Some(looser::asking("stays-asker", false));
    let stays = tokio::time::timeout(PATIENCE, asks.entries("tern", a_follow_of("stays-1"), by))
        .await
        .expect("the link answers the asker that stays in time")
        .expect("its follow is under way");
    let mut heard = heard_until(
        &mut lines,
        |frame| matches!(frame, Frame::Entries { asked, .. } if asked.session == "stays-1"),
    )
    .await;
    // The asker that stays lets go, and its let-go ends what is
    // read: one said for the asker that left was said first, by a
    // task begun before this one let go.
    drop(stays);
    let ended = |frame: &Frame| matches!(frame, Frame::Unentries { .. });
    heard.extend(heard_until(&mut lines, ended).await);
    let asked: Vec<(u64, &str, Option<&str>)> = (heard.iter())
        .filter_map(|frame| match frame {
            Frame::Entries {
                ask, asked, asker, ..
            } => Some((*ask, asked.session.as_str(), asker.as_deref())),
            _ => None,
        })
        .collect();
    assert_eq!(
        asked,
        [(1, "stays-1", Some("stays-asker"))],
        "only the follow whose asker stayed is asked of tern, under the number after \
         the one the link's loop took for the asker that left, as its session: {heard:?}"
    );
    let let_go: Vec<u64> = (heard.iter())
        .filter_map(|frame| match frame {
            Frame::Unentries { ask } => Some(*ask),
            _ => None,
        })
        .collect();
    assert_eq!(
        let_go,
        [1],
        "and that follow alone is let go, none that was never asked: {heard:?}"
    );
}

#[tokio::test]
async fn entries_are_read_for_no_end_a_key_didnt_prove_and_for_no_worker() {
    let unproved = "skiff says a session's entries only over a link that proved who asks: a \
                    key pinned to its name, or its own dial of a line of its SSH file or of a \
                    machine it booked or placed; ask from a machine linked so";
    let a_workers = "skiff says no session's entries for a worker";
    for (carrier, why) in [
        (Carrier::Unkeyed, unproved),
        (Carrier::Sibling, a_workers),
        (Carrier::Claimant, a_workers),
    ] {
        let before = crate::lines::said().len();
        let mut skiff = skiff_reading(carrier, vec![ENTERING.to_owned()], true).await;
        for ask in [1, 2] {
            skiff.asked(ask).await;
            assert_eq!(
                skiff.entered().await,
                (ask, json!({ "Failed": why })),
                "{carrier:?}: refused in this end's words, as how the entries ended"
            );
        }
        assert_eq!(
            skiff.node_asked(),
            [Value::Null; 0],
            "{carrier:?}: its node is asked nothing"
        );
        let said = said_refused(before);
        assert_eq!(
            said.len(),
            1,
            "{carrier:?}: its log says once who was refused, and why: {said:?}"
        );
        assert!(
            said[0].ends_with(&format!(
                " asked skiff for a session's entries, refused: {why}"
            )),
            "{carrier:?}: {said:?}"
        );
    }
}

#[tokio::test]
async fn entries_another_than_its_maker_asks_are_handed_its_node_unvouched_which_judges() {
    for (carrier, from) in [
        (Carrier::Peer, "osprey"),
        (Carrier::Another, "kestrel"),
        (Carrier::Unread, "kestrel"),
        (Carrier::Unkept, "kestrel"),
        (Carrier::WayPinned, "kestrel"),
        (Carrier::Line, "kestrel"),
    ] {
        let says = vec!["{\"Err\":\"only its maker is answered\"}".to_owned()];
        let mut skiff = skiff_reading(carrier, says, false).await;
        skiff.asked(1).await;
        assert_eq!(
            skiff.entered_to_the_end(1).await,
            [json!({"Failed": "skiff refused the entries: only its maker is answered"})],
            "{carrier:?}: what its node refuses is said as the room's refusal"
        );
        assert_eq!(
            skiff.node_asked(),
            [for_machine(from, false)],
            "{carrier:?}: its node is told which machine asked, never that it made skiff"
        );
    }
}

// Which session asks is its node's to judge, so an end hands the
// ask on as that session's over any link a key proved, a worker's
// too, and never as the machine's own, which the person's is. What
// its node refuses of one goes back whole. The ask and its refusal
// are the text a node's own case answers by.
#[tokio::test]
async fn entries_a_session_asks_are_handed_its_node_as_that_sessions() {
    let kept = include_str!("../../wire/tests/entries_as.jsonl").trim_end();
    let (ask, refusal) = kept.split_once('\n').expect("an ask, then its refusal");
    let ask: Value = serde_json::from_str(ask).expect("the kept ask is JSON");
    let unjudged: Value = serde_json::from_str(refusal).expect("the kept refusal is JSON");
    let unjudged = unjudged["Err"].as_str().expect("a refusal's words");
    let refused = format!("skiff refused the entries: {unjudged}");
    let (entries, by) = (&ask["EntriesAs"]["asked"], &ask["EntriesAs"]["asker"]);
    let said = json!({"ask": 1, "asked": entries, "asker": by});
    for (carrier, from, made) in [
        (Carrier::Maker, "kestrel", true),
        (Carrier::Peer, "osprey", false),
        (Carrier::Sibling, "tern", false),
    ] {
        let mut skiff = skiff_reading(carrier, vec![refusal.to_owned()], false).await;
        skiff.hears(&json!({ "Entries": said })).await;
        let ended = skiff.entered_to_the_end(1).await;
        assert_eq!(ended, [json!({ "Failed": refused })], "{carrier:?}");
        let mut handed = ask.clone();
        handed["EntriesAs"]["from"] = json!(from);
        if !made {
            let said = handed["EntriesAs"].as_object_mut().expect("an ask's keys");
            said.remove("made");
        }
        assert_eq!(skiff.node_asked(), [handed], "{carrier:?}: its node, once");
    }
}

// An asker that is no id a session is said by is read as nobody
// only by losing it, and the ask would be answered as the person's.
#[tokio::test]
async fn entries_asked_as_what_is_no_sessions_id_are_refused_and_no_node_is_asked() {
    let no_id = "skiff reads no session in who asks: an id is 1 to 64 lowercase letters, \
                 digits and `-`";
    let unproved = "skiff says a session's entries only over a link that proved who asks: a \
                    key pinned to its name, or its own dial of a line of its SSH file or of a \
                    machine it booked or placed; ask from a machine linked so";
    let long = "a".repeat(65);
    for (carrier, asker, why) in [
        (Carrier::Maker, json!(""), no_id),
        (Carrier::Maker, Value::Null, no_id),
        (Carrier::Maker, json!("AB12"), no_id),
        (Carrier::Sibling, json!("ab 12"), no_id),
        (Carrier::Maker, json!(long), no_id),
        (Carrier::Unkeyed, json!("ab12"), unproved),
        (Carrier::Unkeyed, json!("AB12"), unproved),
    ] {
        let says = vec![ENTERING.to_owned(), "\"Ended\"".to_owned()];
        let mut skiff = skiff_reading(carrier, says, false).await;
        let said = json!({"ask": 1, "asked": {"session": "s1"}, "asker": asker});
        skiff.hears(&json!({ "Entries": said })).await;
        let ended = skiff.entered().await;
        assert_eq!(ended, (1, json!({ "Failed": why })), "{carrier:?}, {asker}");
        let asked = skiff.node_asked();
        assert_eq!(asked, [Value::Null; 0], "{carrier:?}, {asker}: its node");
    }
}

#[tokio::test]
async fn entries_its_node_says_amiss_end_failed_naming_this_machine() {
    let long = "A".repeat(MOST + 4);
    for (says, pieces, why) in [
        (
            vec![ENTERING.to_owned(), out("b25l")],
            1,
            "skiff's node stopped answering before the entries ended".to_owned(),
        ),
        (
            vec![ENTERING.to_owned(), out(&long)],
            0,
            format!(
                "skiff's node said a piece of {} letters, past the {MOST} one frame of \
                 entries carries",
                MOST + 4
            ),
        ),
        (
            vec!["{\"Ok\":\"Carrying\"}".to_owned()],
            0,
            "skiff's node answered an ask for entries with what is no answer to one".to_owned(),
        ),
    ] {
        let mut skiff = skiff_reading(Carrier::Maker, says, false).await;
        skiff.asked(1).await;
        let said = skiff.entered_to_the_end(1).await;
        assert_eq!(said.len(), pieces + 1, "{why}: {said:?}");
        assert_eq!(said.last(), Some(&json!({ "Failed": why })));
    }
    // And a line that is no entry's ends it, saying how it read.
    let says = vec![ENTERING.to_owned(), "{\"Out\":7}".to_owned()];
    let mut skiff = skiff_reading(Carrier::Maker, says, false).await;
    skiff.asked(1).await;
    let said = skiff.entered_to_the_end(1).await;
    let why = said[0]["Failed"].as_str().expect("it failed");
    assert!(
        why.starts_with("skiff's node said what is no entry's: "),
        "{why}"
    );
}
