//! A session's own arrival let on the word of the worker machine
//! that asks it: what skiff's end answers tern, a worker machine
//! beside it, of a quest the machine that made skiff said nothing of
//! to it.
//!
//! Until this skiff let such an arrival only on kestrel's kept word
//! that tern was given the quest, so with kestrel silent a quest it
//! gave tern alone could not move. Kestrel says nothing in any case
//! here: skiff keeps it as the machine that made it, and no word of
//! it for tern. The cases hold skiff's end to this: it lets the
//! arrival where it holds nothing of the quest, keeps a mark of its
//! own that the quest came on tern's word, holds so many quests so
//! and no more, and answers tern the same words whatever it keeps.
//! Each is asked once the one before it is answered, so what one
//! leaves is there for the next.

use super::*;

/// Kestrel said nothing of tern to skiff, and skiff holds nothing of
/// [`CARRIED`]. Tern's end says it carries a session's own arrival,
/// as every end of this build does.
const UNHELD: SessionOwn<'static> = SessionOwn::UNSAID;

/// The mark skiff keeps that it holds a quest on `machine`'s own
/// word, by its name on disk.
pub(super) fn word_of(skiff: &Places, machine: &str, quest: &str) -> PathBuf {
    let pair = skiff.state.join("siblings").join(machine).join(quest);
    pair.join("on-its-word")
}

/// Has skiff hold `many` quests on `machine`'s own word already,
/// none of them [`CARRIED`].
pub(super) fn holds_on_word(skiff: &Places, machine: &str, many: usize) {
    for nth in 0..many {
        let mark = word_of(skiff, machine, &format!("QEST-20261124-HELD{nth:02}"));
        std::fs::create_dir_all(mark.parent().expect("the pair's folder")).expect("made");
        std::fs::write(mark, "").expect("its mark");
    }
}

/// The arrival of `session`, one of tern's that carried itself to
/// skiff with [`CARRIED`], asked started under `ask`.
fn started(ask: u64, session: &str) -> Value {
    let start = Frame::Start {
        ask,
        start: Box::new(own_arrival(session, "ORCH01", "its machine is full")),
        within: None,
    };
    serde_json::to_value(start).expect("a start is said")
}

/// What skiff's end answers each of `frames`, asked by tern over a
/// link its pinned key proved, both declaring themselves worker
/// machines: skiff keeping kestrel as the machine that made it and
/// what `own` says, with what `laid` lays beside before the link
/// opens. Each frame is asked once the one before it is answered.
/// Answers what skiff's node was handed too, and where skiff keeps
/// what it shares, with the folder that holds it.
pub(super) async fn asked_by_tern(
    own: SessionOwn<'_>,
    laid: impl FnOnce(&Places),
    frames: Vec<Value>,
) -> (
    Vec<Reply>,
    Vec<crate::wire::Request>,
    (tempfile::TempDir, Places),
) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let declared = serde_json::to_vec(&declares(true)).expect("a declaration");
    std::fs::write(kept.join("declared.json"), declared).expect("what it declares");
    let mut handed = relays_node(&kept.join("node.sock"));
    let starting = steering(&kept);
    let shares = places_in(&kept);
    keeps_of_its_maker(&shares, MadeBy::Kept("kestrel"), own);
    laid(&shares);
    let marks = shares.clone();
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let _end = tokio::spawn(async move {
        let proven = keyed(member("skiff"), "tern");
        let end = connection(reading, writing);
        run(
            Memory::default(),
            &proven,
            end,
            Some(shares),
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut lines = BufReader::new(far_reading).lines();
    // As this build's end opens: it says it carries a session's own.
    says(&mut far_writing, &tern_opening(Some(declares(true)))).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let mut answers = Vec::new();
    for frame in frames {
        let line = format!("{frame}\n");
        (far_writing.write_all(line.as_bytes()).await).expect("the far end speaks");
        let answered = |frame: &Frame| matches!(frame, Frame::Started { .. });
        let heard = heard_until(&mut lines, answered).await;
        if let Some(Frame::Started { reply, .. }) = heard.into_iter().last() {
            answers.push(reply);
        }
    }
    let handed = std::iter::from_fn(|| handed.try_recv().ok()).collect();
    (answers, handed, (dir, marks))
}

/// Whether `reply` says skiff's node started the arrival.
fn arrived(reply: &Reply) -> bool {
    matches!(reply, Ok(Response::Started(started)) if started.held == "arrived")
}

#[tokio::test]
async fn a_sessions_own_arrival_is_let_on_the_asking_machines_word_where_none_of_its_quest_is_held()
{
    let before = crate::lines::said().len();
    let (answers, handed, (_dir, skiff)) =
        asked_by_tern(UNHELD, |_| {}, vec![started(1, "s1")]).await;
    assert!(
        answers.len() == 1 && answers.iter().all(arrived),
        "skiff's node starts it, kestrel having said nothing of tern: {answers:?}"
    );
    let as_agents = |one: &crate::wire::Request| {
        matches!(
            one,
            crate::wire::Request::Relayed(crate::wire::RelayedStart { from, start, proven: true, made: false })
                if from == "tern" && !start.carries
        )
    };
    assert!(
        handed.len() == 1 && handed.iter().all(as_agents),
        "handed on once, as relayed from tern, proven, as no maker's and as no carry of \
         the person's: {handed:?}"
    );
    assert!(
        skiff.takes_carry("tern", CARRIED).expect("its mark"),
        "its quest's handover is marked as taken from tern, so its files cross"
    );
    assert!(
        word_of(&skiff, "tern", CARRIED).is_file(),
        "and skiff keeps, in a mark of its own, that it holds the quest on tern's word"
    );
    let given = skiff
        .state
        .join("siblings/tern")
        .join(CARRIED)
        .join("given");
    assert!(
        !given.exists(),
        "which is no word of kestrel's that tern was given it"
    );
    let let_in = ", ask the arrival of s1 in QEST-20261124-SKIFF1, its session's own, which \
                  it says ORCH01 ordered, on tern's own word, ";
    let said = crate::lines::said();
    let lets = |line: &String| line.starts_with("carry: let tern, ") && line.contains(let_in);
    assert!(
        said[before..].iter().any(lets),
        "the log says whose word let it: {:?}",
        &said[before..]
    );
}

// What the first arrival leaves is some of the quest held here, which
// would refuse the next: a quest held on tern's word already is let
// on it again, and counted once.
#[tokio::test]
async fn a_quest_held_on_a_machines_word_lets_its_next_session_arrive_and_is_counted_once() {
    let asked = vec![started(1, "s1"), started(2, "s2")];
    let (answers, handed, (_dir, skiff)) = asked_by_tern(UNHELD, |_| {}, asked).await;
    assert!(
        answers.len() == 2 && answers.iter().all(arrived),
        "each is started: {answers:?}"
    );
    assert_eq!(handed.len(), 2, "and handed on: {handed:?}");
    let held = std::fs::read_dir(skiff.state.join("siblings/tern")).expect("tern's folder");
    assert_eq!(held.count(), 1, "one quest is held on tern's word");
}

#[tokio::test]
async fn a_machine_holds_32_quests_on_one_machines_word_and_64_on_all_and_takes_no_more() {
    let one = "skiff keeps no word of the machine that made it that tern was given \
               QEST-20261124-SKIFF1, and tern's own word lets it no more: this machine holds \
               32 hyphae on tern's own word, as many as it holds on one machine's";
    let all = "skiff keeps no word of the machine that made it that tern was given \
               QEST-20261124-SKIFF1, and tern's own word lets it no more: this machine holds \
               64 hyphae on the words of machines beside it, as many as it holds so";
    for (tern, wren, heron, full) in [
        (31, 0, 0, None),
        (32, 0, 0, Some(one)),
        (31, 32, 0, None),
        (31, 32, 1, Some(all)),
    ] {
        let laid = |skiff: &Places| {
            holds_on_word(skiff, "tern", tern);
            holds_on_word(skiff, "wren", wren);
            holds_on_word(skiff, "heron", heron);
        };
        let before = crate::lines::said().len();
        let (answers, handed, (_dir, skiff)) =
            asked_by_tern(UNHELD, laid, vec![started(1, "s1")]).await;
        let marked = word_of(&skiff, "tern", CARRIED).is_file();
        let Some(full) = full else {
            assert!(
                answers.iter().all(arrived) && handed.len() == 1 && marked,
                "under both counts it is let: {tern} {wren} {heron} {answers:?}"
            );
            continue;
        };
        assert_eq!(
            answers,
            vec![nothing_started(UNTOLD)],
            "at a count it is refused, in the words tern is told whatever skiff keeps"
        );
        assert!(
            handed.is_empty() && !marked,
            "with nothing started or marked: {handed:?}"
        );
        let why = format!(", asked: {UNTOLD}, and {full}");
        let refuses = |line: &String| {
            line.starts_with("carry: refused an arrival tern, ") && line.ends_with(&why)
        };
        let said = crate::lines::said();
        assert!(
            said[before..].iter().any(refuses),
            "and the log alone says which count: {:?}",
            &said[before..]
        );
    }
}

#[tokio::test]
async fn an_arrival_weighed_on_the_asking_machines_word_is_answered_yes_and_marks_nothing() {
    let start = own_arrival("s1", "ORCH01", "its machine is full");
    let asked = vec![json!({"Weigh": {"ask": 1, "start": start}})];
    let (answers, handed, (_dir, skiff)) = asked_by_tern(UNHELD, |_| {}, asked).await;
    assert_eq!(
        worded(&answers),
        json!([{"Ok": "Weighed"}]),
        "skiff would let it, and says so"
    );
    assert!(handed.is_empty(), "its node is handed nothing: {handed:?}");
    let marked = skiff.takes_carry("tern", CARRIED).expect("its mark");
    assert!(
        !marked && !word_of(&skiff, "tern", CARRIED).exists(),
        "and nothing is marked, so a weighing counts as no quest held"
    );
}

/// What lays some of a quest on skiff before tern asks.
type Laid<'a> = &'a dyn Fn(&Places);

// Only a quest skiff holds nothing of comes on tern's own word: one it
// holds any of, or that a person took back from tern here, waits on
// kestrel's word as it did, and tern is told the same words for each.
#[tokio::test]
async fn a_quest_a_machine_holds_any_of_is_let_on_no_word_but_its_makers() {
    let held = |own: Own| SessionOwn { own, ..UNHELD };
    let took = |took: Took| SessionOwn { took, ..UNHELD };
    let folder = |path: PathBuf| std::fs::create_dir_all(path).expect("a folder laid");
    let nothing = |_: &Places| {};
    let record = |skiff: &Places| folder(skiff.quests.join(CARRIED));
    let scratch = |skiff: &Places| folder(skiff.scratch.join(CARRIED));
    let beside = |skiff: &Places| folder(skiff.state.join("siblings/wren").join(CARRIED));
    let cases: [(SessionOwn<'_>, Laid<'_>); 10] = [
        (held(Own::Shares), &nothing),
        (held(Own::Stopped), &nothing),
        (held(Own::Marked), &nothing),
        (held(Own::Above), &nothing),
        (held(Own::Spoilt), &nothing),
        (UNHELD, &record),
        (UNHELD, &scratch),
        (UNHELD, &beside),
        (took(Took::Unmarked), &nothing),
        (took(Took::Back), &nothing),
    ];
    for (nth, (own, laid)) in cases.into_iter().enumerate() {
        let (answers, handed, (_dir, skiff)) =
            asked_by_tern(own, laid, vec![started(1, "s1")]).await;
        assert_eq!(
            answers,
            vec![nothing_started(UNTOLD)],
            "case {nth} is refused as any arrival kestrel said nothing of: {own:?}"
        );
        let marked = skiff.takes_carry("tern", CARRIED).expect("its mark");
        assert!(
            handed.is_empty() && !marked && !word_of(&skiff, "tern", CARRIED).exists(),
            "case {nth} starts nothing and marks nothing: {handed:?}"
        );
    }
}

/// The arrival of `session` as [`started`] asks it, landing parked:
/// the start a carry of a session at rest gives it, which starts no
/// pi.
fn landing_parked(session: &str) -> Start {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "ORCH01".to_owned(),
        why: "its machine is full".to_owned(),
    };
    let mut start = crate::carry::parked_arriving(CARRIED, "tern", "skiff", &one, &ordered)
        .expect("a cell's order, with its reason, rides a parked arrival");
    start.once = Some("tern-0123456789abcdef".to_owned());
    start
}

// KP0L6A's term of 18 December 2026: a sibling's end reads an arrival
// that lands parked as the ordered arrival it says it is, so it is
// let on the asking machine's word as a session's own and handed to
// the node whole; and one that says neither who ordered it nor why
// is weighed as an arrival all the same, refused in the words a
// reworded arrival is, and never handed on as any other start.
#[tokio::test]
async fn an_arrival_that_lands_parked_is_let_as_an_ordered_one_and_refused_where_it_names_no_order()
{
    let whole = landing_parked("s1");
    let mut bare = landing_parked("s2");
    bare.command.truncate(7);
    let frames = [(1, whole.clone()), (2, bare)]
        .into_iter()
        .map(|(ask, start)| {
            let start = Frame::Start {
                ask,
                start: Box::new(start),
                within: None,
            };
            serde_json::to_value(start).expect("a start is said")
        })
        .collect();
    let before = crate::lines::said().len();
    let (answers, handed, (_dir, skiff)) = asked_by_tern(UNHELD, |_| {}, frames).await;
    assert!(
        answers.first().is_some_and(arrived),
        "skiff's node starts the one that says who ordered it and why: {answers:?}"
    );
    let as_asked = |one: &crate::wire::Request| {
        matches!(
            one,
            crate::wire::Request::Relayed(crate::wire::RelayedStart { from, start, proven: true, made: false })
                if from == "tern" && start.command == whole.command && !start.carries
        )
    };
    assert!(
        handed.len() == 1 && handed.iter().all(as_asked),
        "handed on once, word for word, as relayed from tern and as no carry of the \
         person's: {handed:?}"
    );
    assert!(
        word_of(&skiff, "tern", CARRIED).is_file(),
        "and skiff keeps that it holds the hypha on tern's word"
    );
    let let_in = ", ask the arrival of s1 in QEST-20261124-SKIFF1, its session's own, which \
                  it says ORCH01 ordered, on tern's own word, ";
    let said = crate::lines::said();
    let lets = |line: &String| line.starts_with("carry: let tern, ") && line.contains(let_in);
    assert!(
        said[before..].iter().any(lets),
        "the log says whose word let it: {:?}",
        &said[before..]
    );
    assert_eq!(
        answers.get(1),
        Some(&nothing_started(
            "its command isn't word for word a carried session's arrival"
        )),
        "one that names no order is refused as an arrival that says too little"
    );
}
