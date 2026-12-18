//! A quest asked for a session of a worker's that this machine's own
//! book of starts started: read to it as to the same session here,
//! whatever its machine was given, where the worker's node says the
//! hold it runs in and this machine's node says of its book that the
//! hold reads so. Home judges: a hold its book started strict and a
//! node that gives no yes each read nothing more than the machine
//! was given, in whatever words the node gives; a node that gives no
//! answer is one to ask again; and a worker whose name was only said
//! is never read to so. A machine beside this one whose ask names a
//! hold is read to as a worker is, and any other its link proved by
//! the book alone; a session said with no hold is read by the book
//! of its session (`read_as_here/`).

use super::*;

mod alone;
mod beside;
mod proved;

/// The hold the asking session runs in on tern, as tern's node says.
pub(super) const HELD: &str = "5e551011";

/// The session tern's node lists in [`HELD`].
pub(super) const SESSION: &str = "20261205-0a1b2c3d4e5f";

/// Who asked tern's node, in its words.
pub(super) const BY: &str = "the worker's session in 5e551011";

/// A quest skiff holds, shares with nobody and gave to no machine.
pub(super) const OURS: &str = "QEST-20261124-SKIFF7";

/// What an end is told of a quest it doesn't reach, held here or not.
const UNREACHED: &str = "skiff answers tern for a hypha it was given that is shared still, and \
                         for one under such a hypha, and this is neither. Nothing above a hypha \
                         is answered yet. Ask for a share of it";

/// The node's yes: its book holds no strict start of the hold.
pub(super) const YES: &str = r#"{"Ok":{"ReadsAsHere":"Yes"}}"#;

/// The node's no for a hold its book started strict, with its reason
/// in the node's own words: the one reason a node gives with a no.
pub(super) const STRICT: &str = r#"{"Ok":{"ReadsAsHere":{"No":"that hold was started strict"}}}"#;

/// What [`book_node`] is given to say where it hears an ask of a
/// hold and hangs up on it, saying nothing.
const HANGS_UP: &str = "";

/// A node at `socket` that says `reads` to an ask of whether a hold
/// reads as here, and answers a quest's ask with a record of its id
/// alone, telling of each ask it hears as the line it came as.
fn book_node(socket: &std::path::Path, reads: &'static str) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let heard = heard.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let asked: Value = serde_json::from_str(&line).expect("a request");
                let said = if asked.get("ReadsAsHere").is_some() {
                    reads.to_owned()
                } else {
                    let record = json!({"id": asked["Hypha"]["quest"]});
                    json!({"Ok": {"Hypha": {"record": record}}}).to_string()
                };
                let _ = heard.send(asked);
                if said != HANGS_UP {
                    let _ = writing.write_all(format!("{said}\n").as_bytes()).await;
                }
            });
        }
    });
    asks
}

/// Tern's ask `ask` for the record of `quest`, with the words
/// `runs` says of where its asker runs.
fn asked_for(ask: u64, quest: &str, runs: &Value) -> Frame {
    let mut said = json!({"ask": ask, "quest": quest, "by": BY});
    for (word, value) in runs.as_object().expect("words of where it runs") {
        said[word] = value.clone();
    }
    serde_json::from_value(json!({"Hypha": said})).expect("a quest's ask")
}

/// Skiff's link with tern, a worker of its: skiff keeps [`OURS`]
/// with the README `readme`, or no such quest where none is given,
/// and its node says `reads` of any hold.
struct Home {
    here: Places,
    /// Where skiff's node listens.
    node: PathBuf,
    link: Linked,
}

impl Home {
    /// Over a link a program of skiff's dialled that releases tern,
    /// to the name a make of skiff's booked: the proof by which
    /// skiff takes what tern's node says of where a session runs.
    async fn linked(reads: &'static str, readme: Option<&str>) -> Self {
        Self::over(true, reads, readme).await
    }

    /// Over a link whose far end only said it is tern.
    async fn only_said(reads: &'static str, readme: Option<&str>) -> Self {
        Self::over(false, reads, readme).await
    }

    async fn over(booked: bool, reads: &'static str, readme: Option<&str>) -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let here = places_in(dir.path());
        if let Some(readme) = readme {
            std::fs::create_dir_all(here.quests.join(OURS)).expect("the quest made");
            std::fs::write(here.quests.join(OURS).join("README.md"), readme)
                .expect("its README written");
        }
        let starting = steering(dir.path());
        let node = starting.node.clone();
        let asks = book_node(&node, reads);
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let kept = here.clone();
        tokio::spawn(async move {
            let said = Connection {
                worker: true,
                ..connection(reading, writing)
            };
            let worker = if booked {
                Connection {
                    releases: true,
                    named: Some(Arc::new(OnceLock::from("tern".to_owned()))),
                    booked: Some("tern".to_owned()),
                    ..said
                }
            } else {
                said
            };
            let (here, starting) = (Some(here), Some(starting));
            run(Memory::default(), &realm("skiff"), worker, here, starting).await
        });
        let (far_reading, mut writing) = tokio::io::split(far);
        says(&mut writing, &tern_opens_taking(true)).await;
        Self {
            here: kept,
            node,
            link: Linked {
                asks,
                lines: BufReader::new(far_reading).lines(),
                writing,
                _kept: dir,
            },
        }
    }

    /// What skiff answers tern's ask `ask` for [`OURS`], asked with
    /// the words `runs`, and each ask its node heard for it.
    async fn answers(&mut self, ask: u64, runs: &Value) -> (Reply, Vec<Value>) {
        self.link.answers(ask, OURS, runs).await
    }
}

/// Tern's end of a link with skiff, what skiff's node tells of each
/// ask it hears, and the folder skiff keeps its own in.
struct Linked {
    asks: mpsc::UnboundedReceiver<Value>,
    lines: FarLines,
    writing: WriteHalf<DuplexStream>,
    _kept: tempfile::TempDir,
}

impl Linked {
    /// What skiff answers tern's ask `ask` for `quest`, asked with
    /// the words `runs`, and each ask its node heard for it.
    async fn answers(&mut self, ask: u64, quest: &str, runs: &Value) -> (Reply, Vec<Value>) {
        says(&mut self.writing, &[asked_for(ask, quest, runs)]).await;
        let answer = started_for(&mut self.lines, &[ask]).await.remove(&ask);
        // The node tells of an ask before it answers it, so each it
        // heard for this one is told by now.
        let heard = std::iter::from_fn(|| self.asks.try_recv().ok()).collect();
        (answer.expect("the ask answered"), heard)
    }
}

/// The lines the log said since it held `before` of them of what
/// tern asked skiff for: a link says lines of its own beside them.
fn asked_since(before: usize) -> Vec<String> {
    crate::lines::said()[before..]
        .iter()
        .filter(|line| line.contains("tern asked skiff for"))
        .cloned()
        .collect()
}

/// What reads `quest`'s record and no document of it.
fn record_alone(quest: &str) -> Response {
    let (record, document) = (json!({"id": quest}), None);
    Response::Hypha(Box::new(crate::wire::Hypha { record, document }))
}

/// The ask skiff's node hears of whether `held` on tern reads as
/// here, for the session [`SESSION`].
fn of_the_book(held: &str) -> Value {
    json!({"ReadsAsHere": {"machine": "tern", "held": held, "session": SESSION}})
}

/// What skiff tells tern of a session its book doesn't read as one
/// of its own, for `reason`.
fn not_as_here(reason: &str) -> String {
    not_as_here_of(OURS, reason)
}

/// [`not_as_here`], of a session that asked for `quest`.
fn not_as_here_of(quest: &str, reason: &str) -> String {
    format!(
        "skiff reads a hypha to a session of tern's as it would to the same session here, by \
         the fence skiff's own book of starts wrote for its hold, and no hold of tern's in \
         that book reads so: {reason}. A hypha's open view is answered to any cell: `mycelium \
         hyphae show {quest} --open`"
    )
}

/// What skiff tells tern of `quest`, asked for a session its book
/// reads as here, where skiff holds none of it or the quest keeps its
/// documents home.
fn no_document_of(quest: &str) -> String {
    format!(
        "skiff's node answers tern no document of {quest}: it holds none of it, or the hypha \
         keeps its documents home. Its open view is answered to any cell: `mycelium hyphae \
         show {quest} --open`"
    )
}

// A session home started on a worker machine reads a quest its
// machine was never given, the map and the queue each cell is told
// to read among them, as the same session at home reads any. Home
// started the session, so home's own book says how it was fenced,
// and it reads by that.
#[tokio::test]
async fn a_session_this_machines_book_started_is_read_a_quest_its_machine_was_never_given() {
    let mut home = Home::linked(YES, Some("# Ours\n")).await;
    let (answer, heard) = home.answers(1, &json!({})).await;
    assert_eq!(
        (answer, heard),
        (Err(UNREACHED.to_owned()), Vec::new()),
        "an ask that names no hold is judged by what tern was given alone, and the book \
         is asked nothing"
    );
    let (answer, heard) = home
        .answers(2, &json!({"held": HELD, "session": SESSION}))
        .await;
    assert_eq!(
        answer,
        Ok(record_alone(OURS)),
        "a quest tern was never given is answered to a session skiff's book started"
    );
    let asked_by = json!({"machine": "tern", "by": BY});
    assert_eq!(
        heard,
        [
            of_the_book(HELD),
            json!({"Hypha": {"quest": OURS, "asked_by": asked_by}})
        ],
        "skiff's node is asked of the hold and the session tern's node named, once, and \
         then for the quest"
    );
}

#[tokio::test]
async fn a_hold_grown_below_another_is_judged_by_the_hold_above_it() {
    let mut home = Home::linked(YES, Some("# Ours\n")).await;
    let runs = json!({"held": HELD, "below": "ab12cd34", "session": SESSION});
    let (answer, heard) = home.answers(1, &runs).await;
    assert!(
        matches!(answer, Ok(Response::Hypha(_))),
        "answered: {answer:?}"
    );
    assert_eq!(
        heard.first(),
        Some(&of_the_book("ab12cd34")),
        "the book is asked of the hold the asker's grew below, which is the one it started"
    );
    let (_, heard) = home.answers(2, &json!({"held": HELD})).await;
    assert_eq!(
        heard.first(),
        Some(&json!({"ReadsAsHere": {"machine": "tern", "held": HELD}})),
        "and of a hold tern's node lists no one session in, with no session named"
    );
}

#[tokio::test]
async fn a_session_read_as_here_is_read_no_quest_that_keeps_its_documents_home() {
    let marked = "---\ndocuments: home\n---\n# Ours\n";
    for (readme, why) in [
        (Some(marked), "a hypha marked to keep its documents home"),
        (None, "a quest skiff doesn't hold, told the same"),
    ] {
        let mut home = Home::linked(YES, readme).await;
        let (answer, heard) = home
            .answers(1, &json!({"held": HELD, "session": SESSION}))
            .await;
        assert_eq!(
            (answer, heard),
            (Err(no_document_of(OURS)), vec![of_the_book(HELD)]),
            "{why}: refused in words that name no share, its node asked for no quest"
        );
    }
}

#[tokio::test]
async fn a_hold_this_machines_book_reads_as_none_of_its_own_is_refused_with_a_call_that_works() {
    for (reads, reason) in [
        (STRICT, "that hold was started strict"),
        // The node's reason is told as it said it, and the log says
        // it on the line it has.
        (
            r#"{"Ok":{"ReadsAsHere":{"No":"that hold\nwas started strict"}}}"#,
            "that hold\nwas started strict",
        ),
    ] {
        let mut home = Home::linked(reads, Some("# Ours\n")).await;
        let before = crate::lines::said().len();
        let (answer, heard) = home
            .answers(1, &json!({"held": HELD, "session": SESSION}))
            .await;
        assert_eq!(
            (answer, heard),
            (Err(not_as_here(reason)), vec![of_the_book(HELD)]),
            "refused in words that say why and end on the call any cell is answered by, \
             and its node is asked for no quest"
        );
        let line = format!(
            "mycelium: tern asked skiff for {OURS}'s record, for {BY:?}, which it doesn't \
             reach and its session doesn't read as here ({}), and was refused",
            reason.replace('\n', " ")
        );
        assert_eq!(
            asked_since(before),
            [line],
            "and the log says once which it was"
        );
        // The call names only an id shaped as a quest's: any other is
        // refused as before, and the book is asked nothing of it.
        let runs = json!({"held": HELD, "session": SESSION});
        assert_eq!(
            home.link.answers(2, "$(no quest's id)", &runs).await,
            (Err(UNREACHED.to_owned()), Vec::new()),
            "an id that is no quest's is refused as unreached, skiff's node asked nothing"
        );
    }
}

#[tokio::test]
async fn a_node_that_gives_no_yes_reads_no_session_as_here() {
    for (reads, why) in [
        (
            r#"{"Err":"not a request this node answers"}"#,
            "not a request this node answers",
        ),
        (
            r#"{"Ok":{"ReadsAsHere":"Later"}}"#,
            "unknown variant `Later`",
        ),
        (r#"{"Ok":"Noted"}"#, "what it said is no answer to that ask"),
    ] {
        let mut home = Home::linked(reads, Some("# Ours\n")).await;
        let before = crate::lines::said().len();
        let (answer, heard) = home
            .answers(1, &json!({"held": HELD, "session": SESSION}))
            .await;
        assert_eq!(
            (answer, heard),
            (Err(UNREACHED.to_owned()), vec![of_the_book(HELD)]),
            "{why}: refused as a quest tern doesn't reach, its node asked for no quest"
        );
        let said = asked_since(before);
        let unsaid = format!(
            "which it doesn't reach and its session doesn't read as here (its node didn't say \
             whether a hold of tern's reads as here: {why}"
        );
        assert!(
            said.len() == 1 && said[0].contains(&unsaid),
            "{why}: the log says once what skiff's node said in place of a yes: {said:?}"
        );
    }
}

// A node that isn't there, or hangs up on the ask of its book, is
// told as one to ask again, where asking again finds the node back:
// told as a quest the worker doesn't reach and may ask a share of,
// the refusal would send a session to ask for what it already has.
#[tokio::test]
async fn a_node_that_gives_no_answer_of_its_book_is_one_to_ask_again() {
    let runs = json!({"held": HELD, "session": SESSION});
    let gone = Err("skiff's node gave no answer for the hypha; ask again".to_owned());
    for (hangs_up, why) in [
        (true, "a node that hangs up on the ask"),
        (false, "a node that isn't there"),
    ] {
        let mut home = Home::linked(HANGS_UP, Some("# Ours\n")).await;
        if !hangs_up {
            std::fs::remove_file(&home.node).expect("nothing listens where its node did");
        }
        let before = crate::lines::said().len();
        let (answer, heard) = home.answers(1, &runs).await;
        let asked = if hangs_up {
            vec![of_the_book(HELD)]
        } else {
            Vec::new()
        };
        assert_eq!(
            (answer, heard),
            (gone.clone(), asked),
            "{why}: told to ask again, and its node is asked for no quest"
        );
        let said = asked_since(before);
        assert!(
            said.len() == 1
                && said[0].contains(
                    "which its node didn't answer: its node didn't say whether a hold of \
                     tern's reads as here: "
                ),
            "{why}: the log says once that the node gave no answer of the hold: {said:?}"
        );
    }
}

// A worker's name is proved ahead of its hello only where a program
// of this machine's that releases it dialled the name a make booked,
// or a place that is the name: a far end that only said the name
// could say any worker's, and the book is asked of a hold under the
// name of the machine it is on. Such an end's word of a hold is
// taken for nothing, as a fence it says is.
#[tokio::test]
async fn a_worker_whose_name_was_only_said_is_read_no_quest_by_its_word_of_a_hold() {
    let mut home = Home::only_said(YES, Some("# Ours\n")).await;
    let before = crate::lines::said().len();
    let runs = json!({"held": HELD, "session": SESSION});
    // A quest skiff holds and ten it doesn't: each is refused the
    // same, and the log says a line of each, by its quest, up to the
    // ten a minute it says of asks refused. Such an end pays nothing
    // to be refused, and counted with the asks a node answers it
    // would spend their lines.
    let nobodys = (0..10).map(|nobody| format!("QEST-20261124-NOBOD{nobody}"));
    let quests: Vec<String> = std::iter::once(OURS.to_owned()).chain(nobodys).collect();
    for (ask, quest) in (1..).zip(&quests) {
        assert_eq!(
            home.link.answers(ask, quest, &runs).await,
            (Err(UNREACHED.to_owned()), Vec::new()),
            "{quest}: refused as a quest tern doesn't reach, and the book is asked nothing"
        );
    }
    let lines = quests[..10].iter().map(|quest| {
        format!(
            "mycelium: tern asked skiff for {quest}'s record, for {BY:?}, which it doesn't \
             reach and its session doesn't read as here (skiff takes no word of tern's of the \
             hold a session runs in: no program of this node's that releases it dialled it: it \
             came in, a key let it in or a line of the SSH file reached it), and was refused"
        )
    });
    assert_eq!(
        asked_since(before),
        lines.collect::<Vec<_>>(),
        "the log says why of each of the first ten, and the eleventh is counted unsaid"
    );
}

// The asking end frames a quest's ask from what its node hands it,
// and this holds that where the session runs is on the frame: an
// end that dropped it would leave every session read by what its
// machine was given, with each half's own cases passing.
#[tokio::test]
async fn where_a_session_runs_crosses_from_the_node_that_said_it_to_the_machine_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path();
    let declared = serde_json::to_vec(&declares(true)).expect("a declaration");
    std::fs::write(kept.join("declared.json"), declared).expect("what it declares");
    let (asks, _answers) = asking_node(&kept.join("node.sock"));
    let starting = Starting {
        asking: Some(Asking::Dialled),
        ..steering(kept)
    };
    let here = Some(places_in(kept));
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let (store, way) = (Memory::default(), connection(reading, writing));
        let keyed = Proven {
            by: member("skiff"),
            far: "tern".to_owned(),
        };
        run(store, &keyed, way, here, Some(starting)).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut opening = tern_opening(Some(declares(true)));
    if let Some(Frame::Hello(hello)) = opening.first_mut() {
        hello.releases = true;
    }
    says(&mut far_writing, &opening).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let whole = json!({"held": HELD, "below": "ab12cd34", "session": SESSION});
    for (ask, runs) in [whole, json!({})].into_iter().enumerate() {
        let mut said = json!({"quest": OURS, "by": BY});
        for (word, value) in runs.as_object().expect("words of where it runs") {
            said[word] = value.clone();
        }
        asks.send(json!({"ask": ask, "asked": {"Hypha": said.clone()}}))
            .expect("the node hands the link an ask");
        let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Hypha { .. })).await;
        let crossed = serde_json::to_value(heard.last()).expect("a frame is written");
        said["ask"] = crossed["Hypha"]["ask"].clone();
        assert_eq!(
            crossed,
            json!({"Hypha": said}),
            "tern is asked with each word skiff's node said of where the session runs, and \
             with none where it said none"
        );
    }
}

#[tokio::test]
async fn a_ledger_this_machine_cant_read_keeps_no_quest_from_a_session_read_as_here() {
    // Tern is given the quest, and its ledger then holds no ledger:
    // written as every writer of one does, by rename.
    let spoil = |home: &Home| {
        let here = &home.here;
        (here.ledgers().hold(OURS).expect("its ledger held"))
            .keep()
            .expect("the quest shared");
        here.give("tern", OURS).expect("the quest given");
        let shared = here.state.join("shared");
        std::fs::write(shared.join("spoilt"), "no ledger").expect("what holds no ledger");
        std::fs::rename(shared.join("spoilt"), shared.join(format!("{OURS}.json")))
            .expect("and put where the ledger was");
    };
    let runs = json!({"held": HELD, "session": SESSION});
    let mut home = Home::linked(YES, Some("# Ours\n")).await;
    spoil(&home);
    let (answer, heard) = home.answers(1, &runs).await;
    assert!(
        matches!(answer, Ok(Response::Hypha(_))) && heard.first() == Some(&of_the_book(HELD)),
        "the book's yes reads the quest, whatever mark of it couldn't be read: {answer:?}, \
         its node asked {heard:?}"
    );
    // Where the book reads the session as none of its own, tern is
    // told so as of any quest, which tells it nothing of what skiff
    // holds, and the fault of this machine's disk is the one the log
    // says.
    let mut home = Home::linked(STRICT, Some("# Ours\n")).await;
    spoil(&home);
    let before = crate::lines::said().len();
    let (answer, _) = home.answers(1, &runs).await;
    assert_eq!(
        answer,
        Err(not_as_here("that hold was started strict")),
        "refused as a session the book doesn't read as here"
    );
    let said = asked_since(before);
    assert_eq!(said.len(), 1, "the log says it once: {said:?}");
    assert!(
        said[0].contains("which it can't say it reaches ("),
        "and says which mark couldn't be read: {said:?}"
    );
    assert!(
        !said[0].contains("started strict"),
        "and not what the book said: {said:?}"
    );
    // And where its node gives no yes, the mark is still the fault
    // the log says: the node's is no fault of this machine's disk.
    let mut home = Home::linked(r#"{"Ok":{"ReadsAsHere":"Later"}}"#, Some("# Ours\n")).await;
    spoil(&home);
    let before = crate::lines::said().len();
    let (answer, _) = home.answers(1, &runs).await;
    assert_eq!(answer, Err(UNREACHED.to_owned()), "refused as unreached");
    let said = asked_since(before);
    assert!(
        said.len() == 1
            && said[0].contains("which it can't say it reaches (")
            && !said[0].contains("its node didn't say"),
        "and the log says once which mark couldn't be read, not what its node said: {said:?}"
    );
}

#[test]
fn where_a_session_runs_crosses_a_link_with_its_quests_ask_and_is_left_out_where_unsaid() {
    let whole = json!({"held": HELD, "below": "ab12cd34", "session": SESSION});
    for runs in [whole, json!({"held": HELD}), json!({})] {
        let mut said = json!({"ask": 7, "quest": OURS, "by": BY});
        for (word, value) in runs.as_object().expect("words") {
            said[word] = value.clone();
        }
        assert_eq!(
            serde_json::to_value(asked_for(7, OURS, &runs)).expect("a frame is written"),
            json!({"Hypha": said}),
            "each word said is written as it was read, and none where none was"
        );
    }
}

// What tern was given is tern's to read, whatever the book says of
// the session that asks: the book reads a session more, never less.
#[tokio::test]
async fn a_quest_its_machine_was_given_is_read_whatever_the_book_says_of_the_session() {
    let mut home = Home::linked(STRICT, Some("# Ours\n")).await;
    (home.here.ledgers().hold(OURS).expect("its ledger held"))
        .keep()
        .expect("the quest shared");
    home.here.give("tern", OURS).expect("the quest given");
    let (answer, heard) = home
        .answers(1, &json!({"held": HELD, "session": SESSION}))
        .await;
    assert!(
        matches!(answer, Ok(Response::Hypha(_))),
        "a quest tern was given is answered to a session of a hold the book started strict: \
         {answer:?}"
    );
    let asked_by = json!({"machine": "tern", "by": BY});
    assert_eq!(
        heard,
        [json!({"Hypha": {"quest": OURS, "asked_by": asked_by}})],
        "and skiff's node is asked of no hold, only for the quest"
    );
}

// An id shaped as no quest's is refused before the book is asked of
// the hold its ask names, and the log says it as a quest the end
// doesn't reach and no more: the line names no id, and says so.
#[tokio::test]
async fn an_id_shaped_as_no_quests_is_said_in_the_log_as_plainly_unreached() {
    let mut home = Home::linked(YES, Some("# Ours\n")).await;
    let before = crate::lines::said().len();
    let runs = json!({"held": HELD, "session": SESSION});
    assert_eq!(
        home.link.answers(1, "$(no quest's id)", &runs).await,
        (Err(UNREACHED.to_owned()), Vec::new()),
        "an id that is no quest's is refused as unreached, skiff's node asked nothing"
    );
    let line = format!(
        "mycelium: tern asked skiff for a hypha named as none is's record, for {BY:?}, which \
         it doesn't reach, and was refused"
    );
    assert_eq!(
        asked_since(before),
        [line],
        "wanted the log to say of an id shaped as none only that tern doesn't reach it"
    );
}

// A worker's node from before the word of a hold, and an asker that
// runs in no hold, ask with no hold named. The link judges such an
// ask by what the machine was given alone and asks its book
// nothing, and the log says that the ask named none: a reader of it
// tells that from a quest plainly not given to a session the book
// was asked of.
#[tokio::test]
async fn an_ask_that_names_no_hold_is_said_in_the_log_as_one_that_named_none() {
    let mut home = Home::linked(YES, Some("# Ours\n")).await;
    let before = crate::lines::said().len();
    assert_eq!(
        home.answers(1, &json!({})).await,
        (Err(UNREACHED.to_owned()), Vec::new()),
        "an ask that names no hold is refused as unreached, and the book is asked nothing"
    );
    let line = format!(
        "mycelium: tern asked skiff for {OURS}'s record, for {BY:?}, which it doesn't reach, \
         and its ask named no hold (its asker runs in none, or tern's build is from before \
         that word), and was refused"
    );
    assert_eq!(
        asked_since(before),
        [line],
        "wanted the log to say that the ask named no hold, and what that may come of"
    );
}

// A session the book reads as here is still read no quest that keeps
// its documents home, and none this machine holds no README of. The
// end is told so, in words that send it for no share; the log,
// which is this machine's own, says that the session read as here
// and what kept the quest from it.
#[tokio::test]
async fn a_quest_kept_home_from_a_session_read_as_here_is_said_so_in_the_log() {
    let marked = "---\ndocuments: home\n---\n# Ours\n";
    for (readme, why) in [
        (Some(marked), "a hypha marked to keep its documents home"),
        (None, "a quest skiff holds no README of"),
    ] {
        let mut home = Home::linked(YES, readme).await;
        let before = crate::lines::said().len();
        let runs = json!({"held": HELD, "session": SESSION});
        assert_eq!(
            home.answers(1, &runs).await,
            (Err(no_document_of(OURS)), vec![of_the_book(HELD)]),
            "{why}: refused in words that name no share, once the book said yes"
        );
        let line = format!(
            "mycelium: tern asked skiff for {OURS}'s record, for {BY:?}, which it doesn't \
             reach, and its session reads as here but the hypha keeps its documents home, or \
             skiff holds no README of it that it can read, and was refused"
        );
        assert_eq!(
            asked_since(before),
            [line],
            "{why}: wanted the log to say the session read as here and the quest is kept home"
        );
    }
}

// A session at home reads any quest home holds; a worker's is
// refused each its machine wasn't given, unless home's book reads
// its session as one here. The end is told the same of every such
// quest and the log's lines are paced, so how often it happens is
// known only where each is counted as it is refused. One home
// answers is counted as nothing: asked of a second end whose book
// reads the session as here, so the case waits on nothing a link
// does of a quest given while it is up. One home holds no record of
// is counted as nothing too: a session at home is read none of it
// either, and an end that asks every machine for a quest would
// otherwise be counted on each as kept from what only one holds.
#[tokio::test]
async fn a_quest_refused_an_end_that_doesnt_reach_it_is_counted_on_this_machine() {
    let mut home = Home::linked(STRICT, Some("# Ours\n")).await;
    std::fs::create_dir_all(&home.here.state).expect("skiff's own folder");
    let began = jiff::Timestamp::now().as_second();
    let runs = json!({"held": HELD, "session": SESSION});
    assert_eq!(
        home.answers(1, &json!({})).await,
        (Err(UNREACHED.to_owned()), Vec::new()),
        "an ask that names no hold is refused a quest tern wasn't given"
    );
    assert_eq!(
        home.answers(2, &runs).await,
        (
            Err(not_as_here("that hold was started strict")),
            vec![of_the_book(HELD)]
        ),
        "as is one of a hold skiff's book started strict"
    );
    let counted = |home: &Home| -> Vec<(String, u64)> {
        let kept = crate::unlike::kept_in(&home.here.state, "work");
        (crate::unlike::read(&kept, began).kinds.into_iter())
            .map(|(name, one)| (name, one.count))
            .collect()
    };
    let none: Vec<(String, u64)> = Vec::new();
    assert_eq!(
        counted(&home),
        [("link:quest-read".to_owned(), 2)],
        "each refusal is counted in skiff's own folder"
    );

    let mut read = Home::linked(YES, Some("# Ours\n")).await;
    std::fs::create_dir_all(&read.here.state).expect("skiff's own folder");
    let (answer, _) = read.answers(1, &runs).await;
    assert!(
        matches!(answer, Ok(Response::Hypha(_))),
        "the quest is answered a session skiff's book reads as here: {answer:?}"
    );
    assert_eq!(counted(&read), none, "and an answer is counted as none");

    let mut bare = Home::linked(STRICT, None).await;
    std::fs::create_dir_all(&bare.here.state).expect("skiff's own folder");
    let (answer, _) = bare.answers(1, &json!({})).await;
    assert_eq!(
        answer,
        Err(UNREACHED.to_owned()),
        "a quest skiff holds no record of is refused in the same words"
    );
    assert_eq!(counted(&bare), none, "and counted as none");
}

// A quest given to a worker while its link is up is answered at its
// next ask. The case lets the quest's ledger go as it is written: a
// link looks at what it shares each second and waits there for a
// ledger another holds, hearing and sending nothing meanwhile, so
// a case that held it to its own end lost its answer whenever a
// look fell before it.
#[tokio::test]
async fn a_quest_given_while_the_link_is_up_is_answered_at_the_next_ask() {
    let mut home = Home::linked(STRICT, Some("# Ours\n")).await;
    let (refused, _) = home.answers(1, &json!({})).await;
    assert_eq!(
        refused,
        Err(UNREACHED.to_owned()),
        "wanted the quest refused before tern was given it"
    );
    let ledgers = home.here.ledgers();
    (ledgers.hold(OURS).expect("its ledger held").keep()).expect("the quest shared");
    home.here.give("tern", OURS).expect("the quest given");
    let (given, _) = home.answers(2, &json!({})).await;
    assert!(
        matches!(given, Ok(Response::Hypha(_))),
        "wanted the quest answered once tern was given it: {given:?}"
    );
}
