//! The lines a session took on the machine a carry takes it from,
//! said on the arrival that lands it parked and kept where it lands.
//!
//! A link sends a session's lines after it for an hour. A session
//! that lands awake is read running, so held to have taken them; one
//! that lands parked would be woken once for a line it took where it
//! was. The node it leaves knows which it settled, and no asker
//! does, so that node says them on its own carry's arrival and the
//! node it lands on keeps them by the proof it keeps that the carry
//! was kept by.

use std::time::Duration;

use super::*;

/// How long a case waits on a look the node makes away from its
/// thread.
const PATIENCE: Duration = Duration::from_secs(30);

/// The id of a line sent `ago` milliseconds before now, ending `tail`.
fn sent(ago: i64, tail: &str) -> String {
    let at = jiff::Timestamp::now().as_millisecond() - ago;
    format!("{at}-7WRKR1-4242-{tail}")
}

/// Has the folder of holds `held` keep `pairs`, each a session and a
/// line, as what the node before settled: the node's account's
/// alone, as a node reads it only so.
fn settled_before(held: &Path, pairs: &[(&str, &str)]) {
    fs::create_dir_all(held).expect("the folder of holds is made");
    fs::set_permissions(held, fs::Permissions::from_mode(0o700))
        .expect("the folder of holds is the node's alone");
    let floor = format!("until {}\n", jiff::Timestamp::now().as_millisecond());
    let each = |(session, line): &(&str, &str)| format!("{session} {line}\n");
    let said: String = std::iter::once(floor)
        .chain(pairs.iter().map(each))
        .collect();
    fs::write(held.join("roused"), said).expect("what was settled is kept");
}

/// Has `node` keep its holds in a folder of `dir` that is its
/// account's alone and holds nothing a node before settled, so its
/// first look keeps what it settles there.
fn keeps_holds(node: &mut Shared<Memory>, dir: &Path) {
    node.held = dir.join("held");
    fs::create_dir_all(&node.held).expect("the folder of holds is made");
    fs::set_permissions(&node.held, fs::Permissions::from_mode(0o700))
        .expect("the folder of holds is the node's alone");
}

/// The start that lands `session` parked on `to` from `from`, as a
/// carry WCJQSG ordered for [`WHY`] gives it.
fn landing_parked(session: &str, (from, to): (&str, &str)) -> Start {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "WCJQSG".to_owned(),
        why: WHY.to_owned(),
    };
    let start = crate::carry::parked_arriving(QUEST, from, to, &one, &ordered)
        .expect("a cell's order, with its reason, rides a parked arrival");
    Start {
        once: None,
        ..start
    }
}

/// `start` saying `settled` of the lines its session took, and
/// `kept` of its carry: written and read as a line is, so it says
/// whatever a node may be sent there.
fn saying_settled(start: &Start, settled: &Value, kept: &Value) -> Start {
    let mut said = serde_json::to_value(start).expect("a start is JSON");
    said["settled"] = settled.clone();
    said["arrival_kept"] = kept.clone();
    serde_json::from_value(said).expect("a start reads, whatever it says was settled")
}

/// What the node whose holds are in `held` keeps as settled, once a
/// look of its own has written it and none runs: each line as
/// `session line`.
async fn settled_in(node: &Shared<Memory>) -> Vec<String> {
    let kept = node.held.join("roused");
    let looked = async {
        while node.rousing.looks() || !kept.exists() {
            tokio::task::yield_now().await;
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    tokio::time::timeout(PATIENCE, looked)
        .await
        .expect("a look of the node's own ends and keeps what it settled");
    let said = fs::read_to_string(&kept).expect("what it settled is read");
    said.lines().skip(1).map(str::to_owned).collect()
}

// VTE40Q's ruling (638f9130): the node a session leaves
// says which lines it settled for it, read off its own record, only
// on the start that lands the session parked and only as the carry
// it carries on asks it. A session may ask a start of that shape and
// say any line was taken, which would keep a line from ever waking
// the session it names: so whatever an ask says there is taken off.
// Only the lines a link may still send after the session are said,
// those sent within the hour it holds one back.
#[tokio::test]
async fn a_node_says_the_lines_it_settled_only_on_its_own_carrys_arrival_that_lands_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.held = dir.path().join("held");
    let now = jiff::SignedDuration::ZERO;
    let ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", WHY), now);
    fs::write(&skiff.carries, format!("{ferrys}\n")).expect("its carry is kept");
    let (minute, hour) = (60_000, 3_600_000);
    let (lately, earlier) = (sent(minute, "aa01"), sent(30 * minute, "aa02"));
    let (long_ago, anothers) = (sent(2 * hour, "aa03"), sent(minute, "aa04"));
    settled_before(
        &skiff.held,
        &[
            ("s-ferry", &long_ago),
            ("s-gull", &anothers),
            ("s-ferry", &earlier),
            ("s-ferry", &lately),
        ],
    );
    let asker_says = json!([sent(minute, "bb01")]);
    let to_tern = ("skiff", "tern");
    let lands = saying_settled(
        &landing_parked("s-ferry", to_tern),
        &asker_says,
        &json!(false),
    );
    let wakes = saying_settled(
        &ordered_start(QUEST, "s-ferry", to_tern, WHY),
        &asker_says,
        &json!(false),
    );
    let mut carrying = skiff.clone();
    carrying.carry_starts = Some(Arc::new(CarryStarts::of_one_begun(jiff::Timestamp::now())));
    for (what, node, start) in [
        ("a session's own ask", &skiff, lands.clone()),
        ("the carry this node carries on", &carrying, lands),
        ("that carry's arrival that wakes", &carrying, wakes),
    ] {
        let began = node
            .counted(agents(), start, 0, Whither::Placed, None)
            .await;
        assert!(
            began.is_ok(),
            "tern's node answers {what} as started: {began:?}"
        );
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let said: Vec<Option<&Value>> = relayed.iter().map(|one| one.get("settled")).collect();
    assert_eq!(
        said,
        [None, Some(&json!([earlier, lately])), None],
        "only the carry this node carries on says what was settled, of the arrival that \
         lands its session parked: the lines of the last hour it settled for that \
         session, oldest first, and nothing an ask said: {relayed:?}"
    );
}

// The node an arrival lands parked on settles what the node it left
// said its session took, before it judges any line against the
// session, and only by the proof it keeps the carry's word by: of a
// parked arrival, relayed over a link a key proved and asked by the
// end holding its claim on the machine left, on a machine that
// declares it lands a session parked. A word that is no line's id
// is passed over and costs the start nothing.
#[tokio::test]
async fn a_machine_settles_the_lines_a_proved_end_says_its_parked_arrival_took() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    keeps_holds(&mut link, dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    declares_it_lands_parked(&link, &json!(true));
    let (yes, no) = (json!(true), json!(false));
    let took = |tail: &str| json!([sent(60_000, tail), "no line's id"]);
    let lands = |session: &str| Start {
        command: landing_parked(session, (MAKER, "skiff")).command,
        ..fenced.clone()
    };
    let wakes = arriving(&fenced, "s-rook", MAKER, Some("WCJQSG"));
    for (what, marked, start) in [
        (
            "no key proved",
            (MAKER, false, true),
            saying_settled(&lands("s-auk"), &took("cc01"), &yes),
        ),
        (
            "no carry kept said by",
            (MAKER, true, true),
            saying_settled(&lands("s-crow"), &took("cc02"), &no),
        ),
        (
            "an arrival that wakes, said by",
            (MAKER, true, true),
            saying_settled(&wakes, &took("cc03"), &yes),
        ),
        (
            "a proved end's own parked arrival, said by",
            (MAKER, true, true),
            saying_settled(&lands("s-lark"), &took("cc04"), &yes),
        ),
    ] {
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "with {what}, it begins: {began:?}");
    }
    link.read_sessions();
    let settled = settled_in(&link).await;
    let of = |session: &str| -> Vec<&String> {
        let its = |pair: &&String| pair.starts_with(&format!("{session} "));
        settled.iter().filter(its).collect()
    };
    let larks = of("s-lark");
    assert!(
        matches!(larks.as_slice(), [one] if one.ends_with("-cc04")),
        "the one line a proved end said its parked arrival took is settled for that \
         session, and the word that is no line's id is passed over: {settled:?}"
    );
    for session in ["s-auk", "s-crow", "s-rook"] {
        assert!(
            of(session).is_empty(),
            "nothing is settled for {session}, whose start had no such proof: {settled:?}"
        );
    }
}

// VTE40Q's term: a landing that never said it lands a session parked
// reads none of what is said settled. The node that sends a parked
// arrival judged the machine by that word, so one that never said it
// was sent a start of that shape by no node that judged.
#[tokio::test]
async fn a_machine_that_declares_no_parked_landing_settles_nothing_said_of_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    keeps_holds(&mut link, dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    let start = Start {
        command: landing_parked("s-lark", (MAKER, "skiff")).command,
        ..fenced.clone()
    };
    let said = saying_settled(&start, &json!([sent(60_000, "dd01")]), &json!(true));
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), said).await;
    assert!(began.is_ok(), "its arrival begins: {began:?}");
    link.read_sessions();
    let settled = settled_in(&link).await;
    assert!(
        settled.is_empty(),
        "a machine that declares no parked landing settles nothing a start said: {settled:?}"
    );
}

/// Has `link`'s machine declare `lands` of whether its launcher
/// lands a carried session parked, beside what it declares.
fn declares_it_lands_parked(link: &Shared<Memory>, lands: &Value) {
    let said = fs::read(&link.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["lands_parked"] = lands.clone();
    let said = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, said).expect("this machine's declaration is written");
}
